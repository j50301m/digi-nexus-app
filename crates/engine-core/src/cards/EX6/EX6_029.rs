//! EX6-029 Mastemon ACE（マスティモンACE） — Digimon / Yellow·Purple / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Angel].
//! Digivolve: Yellow/Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! Digivolve (DNA): [DNA Digivolution] Yellow Lv.5 + purple Lv.5: Cost 0.
//! [Effect]
//!   {Hand} [Counter] ＜Blast DNA Digivolve ([Angewomon] + [LadyDevimon])＞ (1 of your specified
//!     Digimon and 1 specified card in the hand may DNA digivolve into this card.)
//!   [On Play] [When Digivolving] You may play 1 level 5 or lower Digimon card with the [Angel],
//!     [Archangel] or [Fallen Angel] trait from your hand or trash without paying the cost. Then, if
//!     DNA digivolving, place 1 other Digimon at the bottom of its owner's security stack, and trash
//!     cards from the top of your opponent's security stack until it has 4 left.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

/// The DNA result card number (the Blast fuses into this).
const SELF_NUM: &str = "EX6-029";

use crate::decision::prompt::catalog::ex6_029::BLAST_SET_PROMPT;

use crate::decision::prompt::catalog::ex6_029::PLACE_SEC_PICK;

/// The `[On Play]/[When Digivolving]` play target: a Lv.5-or-lower Digimon card with the [Angel],
/// [Archangel] or [Fallen Angel] trait.
fn angel_lv5_or_lower(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::ex6_029::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex6_029::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex6_029::TRAIT_EXACT_3.matches(&d))
}

/// The named Blast DNA materials can be on either the field or in hand.
fn is_blast_material(ctx: &Ctx, source: DnaSource) -> bool {
    ctx.blast_dna_material_available(source, &CARD)
}

/// `{Hand}[Counter]`: the shared DNA picker and executor validate the printed yellow/purple pair.
fn hand_counter_blast_dna(ctx: &Ctx) -> RunResult {
    let field_cands: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            is_blast_material(ctx, DnaSource::Field(inst.iid()))
                && !ctx
                    .game
                    .restricted(ctx.registry, &inst.iid(), Restriction::Digivolve)
        })
        .map(|inst| inst.iid())
        .collect();
    let hand_cands: Vec<CardId> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_material(ctx, DnaSource::Hand(*index)))
        .map(|(_, card)| card.clone())
        .collect();
    if field_cands.is_empty() || hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast DNA Digivolve＞ is optional (a Counter the player may decline): ONE window with
    // an all-or-none combo set — confirming with only the (preselected) ACE target = decline.
    let Some(ace_pos) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    let hand_slot: Vec<DnaSourceCand> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_material(ctx, DnaSource::Hand(*index)))
        .map(|(i, c)| DnaSourceCand::Zone {
            zone: CardZone::Hand,
            index: i,
            card: c.clone(),
        })
        .collect();
    let Some(choice) = ctx.pick_dna_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: vec![(ace_pos, SELF_NUM.to_string())],
        },
        DnaSourceSlots::SlotsMin0 {
            slots: [
                field_cands.into_iter().map(DnaSourceCand::Field).collect(),
                hand_slot,
            ],
            headings: [
                crate::cards::common::GROUP_BLAST_DNA_FIELD.clone(),
                crate::cards::common::GROUP_BLAST_DNA_HAND.clone(),
            ],
        },
        Some(&|_, field, hand| ctx.blast_dna_set_available(ace_pos, field, hand)),
        &BLAST_SET_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing); // declined (target only) — or nothing offerable
    };
    let [
        DnaPickedSource::Field(field_source),
        DnaPickedSource::Zone {
            zone: CardZone::Hand,
            index,
        },
    ] = choice.sources
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDnaDigivolve {
        hand_index: choice.target_idx,
        field_source,
        hand_source: index,
    }]))
}

/// `[On Play]/[When Digivolving]`: optional free play of a Lv.≤5 Angel/Archangel/Fallen-Angel from
/// hand or trash; THEN, if DNA digivolving, place 1 other Digimon at the bottom of its owner's
/// security + trash the opponent's top security cards until 4 remain.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let is_dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    let play = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], angel_lv5_or_lower)?;
    match (is_dna, play) {
        (false, Some(play)) => Ok(Outcome::Sequence(vec![play])),
        (false, None) => Ok(Outcome::Nothing),
        (true, Some(play)) => {
            let me = ctx.self_iid.clone();
            Ok(Outcome::then_sequence(vec![play], move |ctx, _| {
                dna_place_then_trash(ctx, me)
            }))
        }
        (true, None) => dna_place_then_trash(ctx, ctx.self_iid.clone()),
    }
}

fn dna_place_then_trash(ctx: &Ctx, me: Option<Iid>) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::any_digimon().exclude(me), false, &PLACE_SEC_PICK)?
    else {
        return trash_opponent_security_to_four(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::FieldToSecurity {
            iid: target,
            top: false,
            face_up: false,
        }],
        |ctx, _| trash_opponent_security_to_four(ctx),
    ))
}

fn trash_opponent_security_to_four(ctx: &Ctx) -> RunResult {
    let n = ctx.game.security_len(1 - ctx.controller).saturating_sub(4);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: n.min(u8::MAX as usize) as u8,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-029",
    name: "マスティモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    // §4-24: the printed "Yellow/Purple Lv.5: Cost 4" line = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // DNA "Yellow Lv.5 + purple Lv.5: Cost 0" — a single DnaReq (no colour-OR side).
    blast_dna: Some(["エンジェウーモン", "レディーデビモン"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(5),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::ANGEL],
    also_named: &["マスティモン"],
    properties: &[Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast DNA Digivolve ([Angewomon] + [LadyDevimon])＞ (1 of your specified Digimon and 1 specified card in the hand may DNA digivolve into this card.)",
                "［手札］【カウンター】≪ブラストジョグレス《「エンジェウーモン」+「レディーデビモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「天女獸」＋「女惡魔獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“天女兽”+“女恶魔兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 level 5 or lower Digimon card with the [Angel], [Archangel] or [Fallen Angel] trait from your hand or trash without paying the cost. Then, if DNA digivolving, place 1 other Digimon at the bottom of its owner's security stack, and trash cards from the top of your opponent's security stack until it has 4 left.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴に「天使型」/「大天使型」/「堕天使型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、ジョグレス進化していたなら、他のデジモン1体を持ち主のセキュリティの下に置き、相手のセキュリティが4枚になるように上から破棄する。",
                "【登場時】【進化時】從我方手牌/廢卡區中，1張擁有「天使型」/「大天使型」/「墮天使型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，若進行合體進化，將1隻其他的數碼寶貝放置在其持有者的安全區下面，從對方安全區最上面廢除卡片至只有4張。",
                "【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“天使型”/“大天使型”/“堕天使型”特征且等级不高于Lv.5的数码宝贝卡牌。此后，若进行了合步进化，则将另1只数码宝贝置于其持有者的安防区最下方，并丢弃对方安防区最上方的卡牌直到其变为4张。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast_dna(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Yellow Lv.5 [Angewomon] DNA / Blast field source.
    static ANGEWOMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    // A Purple Lv.5 [LadyDevimon] DNA / Blast hand source.
    static LADYDEVIMON: CardDef = CardDef {
        number: "T-LADY",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Angel] Digimon (the free-play target).
    static ANGEL4: CardDef = CardDef {
        number: "T-A4",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static IMMUNE: CardDef = CardDef {
        number: "T-IMM",
        name: "Immunemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentAllEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    static DIGIVOLVE_WATCHER: CardDef = CardDef {
        number: "T-WATCH",
        name: "ウォッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    #[test]
    fn ace_alias_overflow_and_dna_shape() {
        assert!(
            CARD.properties.contains(&Property::Overflow(4)),
            "＜Overflow (-4)＞"
        );
        assert!(crate::test_name_is(&CARD, "マスティモン"), "ACE alias");
        assert!(crate::test_name_is(&CARD, "マスティモンACE"));
        assert_eq!(CARD.dna.len(), 1, "one DnaReq (Yellow Lv.5 + Purple Lv.5)");
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Yellow/Purple Lv.5 single-colour OR lines (§4-24)"
        );
    }

    // DNA digivolve (Yellow [Angewomon] + Purple [LadyDevimon]): the DNA branch fires. Play a free
    // Angel from hand, place 1 other Digimon at the bottom of its owner's security, and trash the
    // opponent's top security cards until 4 remain.
    #[test]
    fn dna_branch_plays_angel_places_sec_and_trashes_to_four() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &LADYDEVIMON, &ANGEL4, &OPP, &JUNK]);
        let mut g = base();
        // Two DNA sources: Yellow Lv.5 [Angewomon] + Purple Lv.5 [LadyDevimon].
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].battle.push(inst(2, &["T-LADY"]));
        // A friendly OTHER Digimon to place at the bottom of ITS owner's (= p0's) security.
        g.players[0].battle.push(inst(3, &["T-JUNK"]));
        g.players[0].hand = vec!["EX6-029".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // §8-1-3 draw
        // Opponent security = 6 → trash down to 4 (2 trashed).
        g.players[1].security = vec![
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play-gate yes
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Angel
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // place iid 3 (friendly) to p0 security bottom
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-029")),
            "DNA digivolved into Mastemon ACE"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A4")),
            "played a free Lv.4 [Angel] from hand"
        );
        // iid 3 was placed at the bottom of p0's security (its owner).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the OTHER Digimon left the field"
        );
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-JUNK"),
            "the placed Digimon sits at p0's security BOTTOM"
        );
        assert_eq!(
            c.players[1].security.len(),
            4,
            "opponent security trashed down to 4"
        );
    }

    #[test]
    fn dna_keeps_four_opponent_security_when_the_placement_is_refused() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &LADYDEVIMON, &IMMUNE, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].battle.push(inst(2, &["T-LADY"]));
        g.players[0].hand = vec!["EX6-029".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"]));
        g.players[1].security = vec![SecCard::down("T-JUNK".into()); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(e.committed().players[1].security.len(), 4);
    }

    #[test]
    fn dna_can_place_the_just_played_digimon_in_security() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &LADYDEVIMON, &ANGEL4, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].battle.push(inst(2, &["T-LADY"]));
        g.players[0].hand = vec!["EX6-029".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&PLACE_SEC_PICK) =>
                {
                    assert_eq!(
                        options.len(),
                        1,
                        "only the just-played Digimon is available"
                    );
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(guard < 20, "decision loop completed");
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert_eq!(
            e.committed().players[0]
                .security
                .first()
                .map(|s| s.card.as_str()),
            Some("T-A4"),
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("T-A4"))
        );
    }

    #[test]
    fn dna_optional_play_stays_optional_after_pending_effect_selection() {
        let reg = Registry::new(vec![
            &CARD,
            &ANGEWOMON,
            &LADYDEVIMON,
            &ANGEL4,
            &DIGIVOLVE_WATCHER,
            &JUNK,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].battle.push(inst(2, &["T-LADY"]));
        g.players[0].battle.push(inst(3, &["T-WATCH"]));
        g.players[0].hand = vec!["EX6-029".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        let mut saw_pending = false;
        let mut saw_optional_step = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    saw_pending = true;
                    assert_eq!(options[0].card, "EX6-029");
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    saw_optional_step = true;
                    assert_eq!(d.prompt.intent, PickIntent::Choose);
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&PLACE_SEC_PICK) =>
                {
                    assert_eq!(options, vec![3]);
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(guard < 30, "decision loop completed");
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_pending,
            "the pending-effect picker preceded the optional play"
        );
        assert!(saw_optional_step, "the free play remained an optional step");
        assert!(e.committed().players[0].hand.iter().any(|c| c == "T-A4"));
        assert_eq!(
            e.committed().players[0]
                .security
                .first()
                .map(|s| s.card.as_str()),
            Some("T-WATCH"),
        );
        assert_eq!(
            e.committed().memory,
            8,
            "the watcher left before its pending effect could activate"
        );
    }

    #[test]
    fn non_dna_declining_an_available_play_never_enters_the_dna_tail() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON, &ANGEL4, &OPP, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[0].hand = vec!["EX6-029".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![])],
        );
        assert!(e.committed().players[0].hand.iter().any(|c| c == "T-A4"));
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    // effect[0] `{Hand}[Counter]` ＜Blast DNA Digivolve ([Angewomon] + [LadyDevimon])＞: during the
    // opponent's attack, fuse the field [Angewomon] with the hand [LadyDevimon] into this ACE for
    // free. The DNA tests around it reach the shared body but never this box.
    #[test]
    fn hand_counter_blast_dna_accepts_both_real_material_orientations() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_st10_05::CARD,
            &crate::cards::card_st10_12::CARD,
            &ATTACKER,
            &JUNK,
        ]);
        for (field_card, hand_card) in [("ST10-05", "ST10-12"), ("ST10-12", "ST10-05")] {
            let mut g = base();
            g.turn = 1; // the opponent's turn — the counter window belongs to p0
            g.memory = -3; // §16-16: the memory sits on the TURN player's (p1's) side
            g.players[0].battle.push(inst(1, &[field_card])); // either named field source
            g.players[0].battle.push(inst(3, &["T-JUNK"])); // the OTHER Digimon the DNA branch places
            g.players[0].hand = vec!["EX6-029".into(), hand_card.into()];
            g.players[0].security = vec![SecCard::down("T-JUNK".into())]; // 1 check → 1 counter window
            g.players[1].battle.push(inst(20, &["T-ATK"]));
            // Opponent security = 6 → the DNA branch trashes it down to 4.
            g.players[1].security = vec![
                SecCard::down("T-JUNK".into()),
                SecCard::down("T-JUNK".into()),
                SecCard::down("T-JUNK".into()),
                SecCard::down("T-JUNK".into()),
                SecCard::down("T-JUNK".into()),
                SecCard::down("T-JUNK".into()),
            ];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            });
            assert_eq!(r, StepResult::AwaitDecision);
            // §11-3-1: the counter window IS the declaration — take the only offer.
            r = e.answer_choice(Answer::Indices(vec![0]));
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseGrouped {
                        options, groups, ..
                    } => e.answer_choice(crate::cards::common::dna_grouped_answer(
                        &options,
                        &groups,
                        "EX6-029",
                        &[field_card, hand_card],
                    )),
                    // The DNA branch's mandatory "place 1 OTHER Digimon" pick — the friendly iid 3.
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                        e.answer_choice(Answer::Iids(vec![3]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("EX6-029")),
                "＜Blast DNA Digivolve＞ fused the field + hand materials into Mastemon ACE"
            );
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "the selected field material was consumed"
            );
            assert!(
                !c.players[0].hand.iter().any(|x| x == hand_card),
                "the selected hand material left the hand"
            );
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 3),
                "the DNA branch placed the OTHER Digimon into security"
            );
            assert_eq!(
                c.players[1].security.len(),
                4,
                "the DNA branch trashed the opponent's security down to 4"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(c.memory, -3, "Blast DNA does not pay memory");
        }
    }

    // [On Play] WITHOUT DNA (a normal play): free Angel play still allowed, but NO security
    // placement / trash (the DNA gate is closed).
    #[test]
    fn non_dna_play_no_security_manipulation() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &OPP, &JUNK]);
        let mut g = base();
        g.memory = 7;
        g.players[0].battle.push(inst(3, &["T-JUNK"])); // a would-be place target
        g.players[0].hand = vec!["EX6-029".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[1].security = vec![
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
        ];
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A4")),
            "the free Angel play happened on a non-DNA play"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 3),
            "no security placement on a non-DNA play"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before,
            "no opponent security trash on a non-DNA play"
        );
    }
}
