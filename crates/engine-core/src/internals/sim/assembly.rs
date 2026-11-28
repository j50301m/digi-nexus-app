//! Assembly uses the common physical-material constraints with an exact total (§7-3-2-4).
use super::xros_link::{MaterialCandidate, MaterialPlayMode};
use super::*;

impl Sim<'_> {
    pub(super) fn assembly(
        &mut self,
        player: Pid,
        hand_idx: usize,
        trash_indices: &[usize],
    ) -> Result<(), NeedDecision> {
        if self.probe_reads_active() && player == self.game.turn && self.game.phase == Phase::Main {
            self.probe_read_card(ZoneId::Hand(player), hand_idx)?;
        }
        if !self.read_query(|r| r.can_initiate_assembly(player, hand_idx))? {
            return Ok(());
        }
        let declared: Vec<_> = trash_indices
            .iter()
            .copied()
            .map(XrosMaterial::Trash)
            .collect();
        let prepared = self.prepare_material_play(
            player,
            super::xros_link::XrosCardSource::Hand(hand_idx),
            &declared,
            false,
            |sim, card, preparation, declared| {
                let Some(req) = sim.registry.get(card).and_then(|d| d.assembly.as_ref()) else {
                    return Ok(None);
                };
                if sim.read_query(|r| r.cant_play_digimon_under_dp(player, card))? {
                    return Ok(None);
                }
                sim.choose_assembly_materials(
                    player,
                    card,
                    req,
                    declared,
                    &[],
                    (Payment::FULL, preparation.reduction, Zone::BattleArea),
                )
                .map(|materials| {
                    materials.map(|materials| {
                        let reduction = if materials.is_empty() {
                            0
                        } else {
                            req.discount
                        };
                        (materials, MaterialPlayMode::Assembly(reduction))
                    })
                })
            },
            0,
        )?;
        if let Some(prepared) = prepared {
            self.enter_prepared_material_play(prepared, 0)?;
        }
        Ok(())
    }

    pub(super) fn choose_assembly_materials(
        &mut self,
        player: Pid,
        card: &CardId,
        req: &AssemblyReq,
        declared: &[XrosMaterial],
        reserved: &[(ZoneId, usize)],
        pricing: (Payment, i32, Zone),
    ) -> Result<Option<Vec<XrosMaterial>>, NeedDecision> {
        let (cands, constraints) =
            self.read_query(|r| r.assembly_candidates(player, card, req, reserved))?;
        let min = assembly_count(req);
        if min == 0 || constraints.complete_selection(&[], min).is_none() {
            return Ok(None);
        }
        let selected = if declared.is_empty() {
            let answer = crate::decision::gateway::read(
                self.answers,
                &mut self.used,
                Some(&self.decisions),
                AnswerPolicy {
                    chooser: player,
                    scope: DecisionScope::default(),
                    decline: None,
                    automatic: None,
                },
                |answer| match answer {
                    Answer::Indices(ix)
                        if ix.is_empty() || (ix.len() == min && constraints.accepts(ix)) =>
                    {
                        Some(ix.clone())
                    }
                    _ => None,
                },
            );
            let Some(selected) = answer else {
                let preview = self.read_query(|r| {
                    r.material_preview(
                        player,
                        card,
                        pricing.0,
                        pricing.1,
                        MaterialPlayMode::Assembly(req.discount),
                        min,
                        pricing.2,
                    )
                })?;
                let label = match req.materials {
                    AssemblyMaterials::Slots(_) => &ASSEMBLY_MATERIALS,
                    AssemblyMaterials::DifferentLevels { .. } => &DIFFERENT_LEVELS,
                    AssemblyMaterials::DifferentColors { .. } => &DIFFERENT_COLORS,
                };
                let mut prompt = DecisionPrompt::system_labeled(
                    PickIntent::Choose,
                    card.clone(),
                    label.text().clone(),
                );
                if req.materials.ordered_selection() {
                    prompt.selection_order = (0..cands.len()).collect();
                }
                return Err(NeedDecision::new(Decision {
                    chooser: player,
                    kind: DecisionKind::ChooseMaterials {
                        options: cands.iter().map(|c| c.display.clone()).collect(),
                        zones: cands.iter().map(|c| c.zone).collect(),
                        locations: cands.iter().map(MaterialCandidate::location).collect(),
                        requirements: vec![],
                        constraints,
                        min,
                        optional: true,
                        preview: Some(preview),
                    },
                    prompt,
                }));
            };
            selected
        } else {
            let selected: Option<Vec<_>> = declared
                .iter()
                .map(|m| cands.iter().position(|c| c.material == *m))
                .collect();
            let Some(selected) = selected else {
                return Ok(None);
            };
            if selected.len() != min || !constraints.accepts(&selected) {
                return Ok(None);
            }
            selected
        };
        if selected.is_empty() {
            return Ok(Some(vec![]));
        }
        if req.materials.ordered_selection() {
            Ok(Some(
                selected
                    .into_iter()
                    .rev()
                    .filter_map(|index| cands.get(index).map(|candidate| candidate.material))
                    .collect(),
            ))
        } else {
            self.order_materials(player, card, cands, constraints, selected)
        }
    }
}

impl Reader<'_> {
    pub(crate) fn describe_play_options(
        &self,
        decision: &mut Decision,
        player: Pid,
        fallback: CardZone,
        role: Option<usize>,
        accepts: impl Fn(LiveCard<'_>) -> bool,
    ) {
        let (options, zones, hidden) = match &decision.kind {
            DecisionKind::ChooseCards {
                options,
                zones,
                hidden,
                ..
            } => (options, zones.as_slice(), hidden.as_slice()),
            DecisionKind::ChooseGrouped { options, zones, .. }
            | DecisionKind::ChooseCardsSumCapped { options, zones, .. } => {
                (options, zones.as_slice(), &[][..])
            }
            DecisionKind::ChooseRevealedRoles { options, .. } if role.is_some() => {
                (options, &[][..], &[][..])
            }
            _ => return,
        };
        for (index, card) in options.iter().enumerate() {
            if hidden.get(index) == Some(&true)
                || self
                    .registry
                    .get(card)
                    .is_none_or(|def| !accepts(LiveCard::loose(def)))
            {
                continue;
            }
            if let (Some(role), DecisionKind::ChooseRevealedRoles { roles, .. }) =
                (role, &decision.kind)
                && roles.get(role).is_none_or(|r| {
                    !r.groups
                        .iter()
                        .any(|g| g.max > 0 && g.eligible.contains(&index))
                })
            {
                continue;
            }
            if let (Some(role), DecisionKind::ChooseGrouped { groups, .. }) = (role, &decision.kind)
                && groups
                    .get(role)
                    .is_none_or(|group| group.max == 0 || !group.eligible.contains(&index))
            {
                continue;
            }
            let from = zones.get(index).copied().unwrap_or(fallback);
            if decision
                .prompt
                .assembly_notes
                .iter()
                .any(|(id, zone, _)| id == card && *zone == from)
            {
                continue;
            }
            if let Some(note) = self.assembly_unavailable(player, card, from) {
                decision
                    .prompt
                    .assembly_notes
                    .push((card.clone(), from, note));
            }
        }
    }

    pub(crate) fn assembly_unavailable(
        &self,
        player: Pid,
        card: &str,
        from: CardZone,
    ) -> Option<PromptText> {
        let req = self.registry.get(card)?.assembly.as_ref()?;
        let reserved = if from == CardZone::Trash {
            self.game
                .players
                .get(player)?
                .trash
                .iter()
                .position(|c| c.number() == card)
                .map(|i| vec![(ZoneId::Trash(player), i)])
                .unwrap_or_default()
        } else {
            vec![]
        };
        let (cands, constraints) = self.assembly_candidates(player, card, req, &reserved);
        let required = assembly_count(req);
        if required > 0 && constraints.complete_selection(&[], required).is_some() {
            return None;
        }
        let available = cands.len();
        Some(if available < required {
            PromptText::owned(
                format!(
                    "Assembly currently unavailable: requires {required} matching materials; {available} available."
                ),
                format!(
                    "現在アセンブリできません：必要な素材は{required}枚、候補は{available}枚です。"
                ),
                format!("目前無法使用集結：需要 {required} 張符合素材，目前只有 {available} 張。"),
                format!("目前无法使用组装：需要 {required} 张符合素材，目前只有 {available} 张。"),
            )
        } else {
            crate::decision::prompt::catalog::engine_sim_assembly::UNAVAILABLE
                .text()
                .clone()
        })
    }

    pub(super) fn assembly_candidates(
        &self,
        player: Pid,
        into: &str,
        req: &AssemblyReq,
        reserved: &[(ZoneId, usize)],
    ) -> (Vec<MaterialCandidate>, MaterialConstraints) {
        let mut cands = Vec::new();
        let mut defs = Vec::new();
        let Some(into) = self.registry.get(into) else {
            return (cands, assembly_constraints(&[], req, &CardDef::EMPTY));
        };
        if let Some(side) = self.game.players.get(player) {
            for (index, card) in side.trash.iter().enumerate() {
                if reserved.contains(&(ZoneId::Trash(player), index)) {
                    continue;
                }
                let Some(def) = self.registry.get(card) else {
                    continue;
                };
                let groups = assembly_eligible(def, req, into);
                if groups.is_empty() {
                    continue;
                }
                cands.push(MaterialCandidate {
                    material: XrosMaterial::Trash(index),
                    display: card.number().clone(),
                    zone: CardZone::Trash,
                    groups,
                    wildcard: false,
                });
                defs.push(def);
            }
        }
        (cands, assembly_constraints(&defs, req, into))
    }
}

fn assembly_count(req: &AssemblyReq) -> usize {
    req.materials.count()
}

fn assembly_constraints(
    defs: &[&CardDef],
    req: &AssemblyReq,
    into: &CardDef,
) -> MaterialConstraints {
    let mut conflicts = Vec::new();
    if req.distinct_names {
        for (i, a) in defs.iter().enumerate() {
            for (j, b) in defs.iter().enumerate().skip(i + 1) {
                if crate::same_name_identity(
                    (a.name, crate::in_collision_family(a)),
                    (b.name, crate::in_collision_family(b)),
                ) {
                    conflicts.push([i, j]);
                }
            }
        }
    }
    let eligible: Vec<Vec<usize>> = defs
        .iter()
        .map(|def| assembly_eligible(def, req, into))
        .collect();
    let capacities = match &req.materials {
        AssemblyMaterials::Slots(slots) => {
            slots.iter().map(|slot| usize::from(slot.count)).collect()
        }
        AssemblyMaterials::DifferentLevels { .. } => {
            vec![1; eligible.iter().flatten().max().map_or(0, |role| role + 1)]
        }
        AssemblyMaterials::DifferentColors { .. } => vec![1; 7],
    };
    MaterialConstraints {
        eligible,
        capacities,
        wildcards: vec![],
        conflicts,
        limits: if req.materials.ordered_selection() {
            vec![MaterialLimit {
                min: assembly_count(req),
                max: assembly_count(req),
                indices: (0..defs.len()).collect(),
            }]
        } else {
            vec![]
        },
    }
}

fn assembly_eligible(def: &CardDef, req: &AssemblyReq, into: &CardDef) -> Vec<usize> {
    match &req.materials {
        AssemblyMaterials::Slots(slots) => slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.matches(def, into).then_some(index))
            .collect(),
        AssemblyMaterials::DifferentLevels { is, max_level, .. } if is(LiveCard::loose(def)) => {
            let mut levels: Vec<_> = def
                .level
                .raw()
                .into_iter()
                .chain(
                    def.assembly_treat_as
                        .iter()
                        .filter(|rule| crate::card_def::name_is_for(def, into, rule.target_name))
                        .map(|rule| rule.level),
                )
                .filter(|level| max_level.is_none_or(|max| *level <= max))
                .map(usize::from)
                .collect();
            levels.sort_unstable();
            levels.dedup();
            levels
        }
        AssemblyMaterials::DifferentColors { is, .. } if is(LiveCard::loose(def)) => {
            def.colors.iter().map(|color| *color as usize).collect()
        }
        _ => vec![],
    }
}

pub(super) fn assembly_fillable(
    trash: &[&'static CardDef],
    req: &AssemblyReq,
    into: &CardDef,
) -> bool {
    let count = assembly_count(req);
    count > 0
        && assembly_constraints(trash, req, into)
            .complete_selection(&[], count)
            .is_some()
}

use crate::decision::prompt::catalog::engine_sim_assembly::{
    ASSEMBLY_MATERIALS, DIFFERENT_COLORS, DIFFERENT_LEVELS,
};

#[cfg(test)]
mod tests {
    use crate::*;

    fn is_partmon(def: &CardDef) -> bool {
        crate::card_def::name_contains(def, "Partmon")
    }

    // Fixture: "Assembly -2: 2 [Partmon]" (one slot, count 2) — play cost 6.
    static ASM: CardDef = CardDef {
        number: "T-ASM",
        name: "Assemblymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        assembly: Some(AssemblyReq {
            discount: 2,
            materials: AssemblyMaterials::Slots(&[AssemblySlot {
                level: None,
                is: |card| is_partmon(card.definition()),
                count: 2,
            }]),
            distinct_names: false,
        }),
        ..CardDef::EMPTY
    };
    // Same requirement but "w/different names".
    static ASM_DISTINCT: CardDef = CardDef {
        number: "T-ASMD",
        name: "Distinctmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        assembly: Some(AssemblyReq {
            discount: 2,
            materials: AssemblyMaterials::Slots(&[AssemblySlot {
                level: None,
                is: |card| is_partmon(card.definition()),
                count: 2,
            }]),
            distinct_names: true,
        }),
        ..CardDef::EMPTY
    };
    static PART_A: CardDef = CardDef {
        number: "T-PARTA",
        name: "Partmon A",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PART_B: CardDef = CardDef {
        number: "T-PARTB",
        name: "Partmon B",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn play_advisories_keep_owner_zone_role_and_visibility() {
        static SELF_MATERIAL: CardDef = CardDef {
            number: "SELF-MATERIAL",
            name: "Self material",
            card_type: CardType::Digimon,
            assembly: Some(AssemblyReq {
                discount: 1,
                distinct_names: false,
                materials: AssemblyMaterials::Slots(&[AssemblySlot {
                    level: None,
                    is: |d| d.definition().number == "SELF-MATERIAL",
                    count: 1,
                }]),
            }),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SELF_MATERIAL]);
        let mut game = Game::new();
        game.players[0].trash = vec!["SELF-MATERIAL".into()];
        let reader = crate::sim::Reader::new(&game, &registry);
        let mut choice = Decision {
            chooser: 1,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options: vec!["SELF-MATERIAL".into(); 3],
                min: 0,
                max: 1,
                zones: vec![CardZone::Hand, CardZone::Trash, CardZone::Security],
                hidden: vec![false, false, true],
                name_keys: vec![],
                piles: vec![],
                positions: vec![],
                allow_none: false,
            },
            prompt: DecisionPrompt::system(PickIntent::Choose),
        };
        reader.describe_play_options(&mut choice, 0, CardZone::Hand, None, |_| true);
        assert_eq!(choice.prompt.assembly_notes.len(), 1);
        assert_eq!(choice.prompt.assembly_notes[0].1, CardZone::Trash);
        choice.prompt.assembly_notes.clear();
        reader.describe_play_options(&mut choice, 1, CardZone::Hand, None, |_| true);
        assert_eq!(choice.prompt.assembly_notes.len(), 2);
        choice.prompt.assembly_notes.clear();
        reader.describe_play_options(&mut choice, 1, CardZone::Hand, None, |_| false);
        assert!(choice.prompt.assembly_notes.is_empty());

        choice.kind = DecisionKind::ChooseRevealedRoles {
            optional: false,
            options: vec!["SELF-MATERIAL".into()],
            roles: vec![
                RevealRole {
                    label: PromptText::new("Add to hand", "手札に加える", "加入手牌", "加入手牌"),
                    groups: vec![PickGroup {
                        label: GroupLabel::Text(PromptText::uniform("material")),
                        eligible: vec![0],
                        min: 0,
                        max: 1,
                    }],
                },
                RevealRole {
                    label: PromptText::new("Play", "登場", "登場", "登场"),
                    groups: vec![PickGroup {
                        label: GroupLabel::Text(PromptText::uniform("material")),
                        eligible: vec![],
                        min: 0,
                        max: 1,
                    }],
                },
            ],
        };
        reader.describe_play_options(&mut choice, 1, CardZone::Deck, Some(1), |_| true);
        assert!(choice.prompt.assembly_notes.is_empty());
        if let DecisionKind::ChooseRevealedRoles { roles, .. } = &mut choice.kind {
            roles[1].groups[0].eligible.push(0);
        }
        reader.describe_play_options(&mut choice, 1, CardZone::Deck, Some(1), |_| true);
        assert_eq!(choice.prompt.assembly_notes.len(), 1);

        choice.prompt.assembly_notes.clear();
        choice.kind = DecisionKind::ChooseGrouped {
            allow_none: false,
            options: vec!["SELF-MATERIAL".into(); 2],
            groups: vec![
                PickGroup {
                    label: GroupLabel::Text(PromptText::uniform("Play")),
                    eligible: vec![0],
                    min: 0,
                    max: 1,
                },
                PickGroup {
                    label: GroupLabel::Text(PromptText::uniform("Unsuspend")),
                    eligible: vec![1],
                    min: 0,
                    max: 1,
                },
            ],
            locations: vec![],
            zones: vec![CardZone::UnderTamer, CardZone::Battle],
            zone_limits: vec![],
            min_total: 0,
            combos: vec![vec![0], vec![1]],
            color_sets: vec![],
            headings_always: true,
        };
        reader.describe_play_options(&mut choice, 1, CardZone::Hand, Some(0), |_| true);
        assert_eq!(choice.prompt.assembly_notes.len(), 1);
        assert_eq!(choice.prompt.assembly_notes[0].1, CardZone::UnderTamer);
    }

    fn game_with(hand: &[&str], trash: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // The empty TEMPLATE action (what the UI/bot submits) now pauses on a material
    // pick per slot instead of silently no-oping, and the answered picks land the play.
    // Revert the interactive branch in `Sim::assembly` → the act is Idle with no play → fails.
    #[test]
    fn empty_template_collects_materials_and_plays() {
        let reg = Registry::new(vec![&ASM, &PART_A, &PART_B, &JUNK]);
        let g = game_with(&["T-ASM"], &["T-JUNK", "T-PARTA", "T-PARTB"]);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: Vec::new(),
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the template pauses on the slot pick"
        );
        let d = e.decision().expect("pending material pick");
        match d.kind.selection_kind() {
            DecisionKind::ChooseMaterials {
                options,
                min,
                constraints,
                ..
            } => {
                assert_eq!(
                    options,
                    &vec!["T-PARTA".to_string(), "T-PARTB".into()],
                    "only slot-matching trash cards are offered"
                );
                assert_eq!(*min, 2);
                assert_eq!(constraints.capacities.iter().sum::<usize>(), 2);
            }
            k => panic!("expected ChooseCards, got {k:?}"),
        }
        assert_eq!(d.prompt.selection_order, vec![0, 1]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0].battle.first().expect("Assemblymon landed");
        assert_eq!(
            inst.stack(),
            vec!["T-PARTA".to_string(), "T-PARTB".into(), "T-ASM".into()],
            "materials underneath, Assembly card on top"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-JUNK".to_string()],
            "only the picked materials left the trash"
        );
        assert_eq!(c.memory, 3 - (6 - 2), "cost 6 − 2 flat discount");
    }

    // A template whose trash can never exactly fill the requirement is withheld from
    // `legal_actions` (it used to surface and silently no-op — the bot looped on it). Revert the
    // fillable gate in `Reader::can_initiate_assembly` → the action appears → fails.
    #[test]
    fn unfillable_template_not_in_legal_actions() {
        let reg = Registry::new(vec![&ASM, &PART_A, &JUNK]);
        // Only ONE matching material for a count-2 slot.
        let g = game_with(&["T-ASM"], &["T-PARTA", "T-JUNK"]);
        let has_assembly = legal_actions(&g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| matches!(a, Action::Assembly { .. }));
        assert!(
            !has_assembly,
            "an unfillable Assembly template must not surface"
        );
        // …and a directly-submitted template stays the legal no-op.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: Vec::new(),
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].battle.is_empty());
    }

    // §2-3-1-4 / Q3824: an ACE copy and its base are ONE name, so a "w/different names"
    // requirement counts them once. The Japanese face prints the suffix flush (「ベルゼブモンACE」),
    // which is why a strip of " ACE" with a space never fired. Put the space back in
    // `crate::base_name` → the pair below is accepted → red.
    #[test]
    fn an_ace_copy_shares_its_base_name() {
        static PART_ACE: CardDef = CardDef {
            number: "T-PARTACE",
            name: "Partmon AACE",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&ASM_DISTINCT, &PART_A, &PART_ACE]);
        let g = game_with(&["T-ASMD"], &["T-PARTA", "T-PARTACE"]);
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Assembly { .. }))
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![0, 1]
            }),
            StepResult::Idle
        );
        assert!(e.game().players[0].battle.is_empty());
    }

    // One selection validates different names and carries the placement order.
    #[test]
    fn distinct_names_single_window_greys_and_rejects_duplicates() {
        let reg = Registry::new(vec![&ASM_DISTINCT, &PART_A, &PART_B]);
        let g = game_with(&["T-ASMD"], &["T-PARTA", "T-PARTA", "T-PARTB"]);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: Vec::new(),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // ONE window for the whole distinct-names slot, name keys parallel to
        // the options so the UI can grey the second same-name copy live.
        match e.decision().expect("material pick").kind.selection_kind() {
            DecisionKind::ChooseMaterials {
                options,
                min,
                constraints,
                ..
            } => {
                assert_eq!(options.len(), 3);
                assert_eq!(*min, 2);
                assert_eq!(constraints.conflicts, vec![[0, 1]]);
            }
            k => panic!("expected ChooseMaterials, got {k:?}"),
        }
        // A same-name pair is INVALID — the decision re-raises without consuming it.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision,
            "two copies of the same name must be rejected"
        );
        // A distinct pair completes the Assembly in the submitted order.
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![2, 0])),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0].battle.first().expect("Distinctmon landed");
        assert_eq!(
            inst.stack(),
            vec!["T-PARTA".to_string(), "T-PARTB".into(), "T-ASMD".into()]
        );
        assert_eq!(c.players[0].trash, vec!["T-PARTA".to_string()]);
    }
    #[test]
    fn explicit_materials_require_full_payment_and_respect_the_lock() {
        let reg = Registry::new(vec![
            &ASM,
            &PART_A,
            &PART_B,
            &crate::cards::card_st12_03::CARD,
        ]);
        for (memory, locked, played, after) in [
            (-5, true, false, -5),
            (-4, true, true, -10),
            (-5, false, true, -9),
        ] {
            let mut game = game_with(&["T-ASM"], &["T-PARTA", "T-PARTB"]);
            game.memory = memory;
            game.next_iid = 10;
            if locked {
                game.players[1]
                    .battle
                    .push(Instance::new(1, vec!["ST12-03".into()]));
            }
            let mut engine = Engine::new(game, &reg);
            let step = engine.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![1, 0],
            });
            if step == StepResult::AwaitDecision {
                assert!(matches!(
                    engine.decision().unwrap().kind,
                    DecisionKind::OrderCards { .. }
                ));
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![1, 0])),
                    StepResult::Idle
                );
            } else {
                assert_eq!(step, StepResult::Idle);
            }
            let game = engine.committed();
            assert_eq!(game.memory, after);
            assert_eq!(game.players[0].battle.len(), usize::from(played));
            if played {
                assert_eq!(
                    game.players[0].battle[0].stack(),
                    &["T-PARTA", "T-PARTB", "T-ASM"]
                );
                assert!(game.players[0].hand.is_empty());
                assert!(game.players[0].trash.is_empty());
            } else {
                assert_eq!(game.players[0].hand, ["T-ASM"]);
                // Materials were placed before the final quote failed, then trashed.
                assert_eq!(game.players[0].trash, ["T-PARTA", "T-PARTB"]);
            }
        }
    }
}
