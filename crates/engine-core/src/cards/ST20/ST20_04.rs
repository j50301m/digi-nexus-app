//! ST20-04 Garudamon（ガルダモン） — Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Birdkin]/[ADVENTURE], Vaccine, rarity R.
//! Digivolve: (a) [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3
//!            (b) Red Lv.4: Cost 3
//! Effect: [On Play] [When Digivolving] For the turn, 1 of your Digimon gains ＜Security A. +1＞,
//!         and for every 2 colors your Tamers have, gets +2000 DP. (This Digimon checks 1
//!         additional security card.)
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of
//!         them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn.
//!         Then, 1 of your Digimon may attack.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_04::PUMP_PICK;

fn pump_one_of_yours(ctx: &Ctx) -> RunResult {
    // Snapshot before any op applies (pure model): distinct colours across ALL your battle
    // Tamers — unfiltered ("your Tamers"), unlike ST20-09's [ADVENTURE]-scoped count.
    let colors = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true);
    let dp = 2000 * (colors as i32 / 2);
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PUMP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = vec![Op::GrantKeyword {
        targets: vec![target.clone()],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }];
    if dp > 0 {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: dp,
            duration: Duration::ThisTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST20-04",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BIRDKIN, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] For the turn, 1 of your Digimon gains ＜Security A. +1＞, and for every 2 colors your Tamers have, gets +2000 DP. (This Digimon checks 1 additional security card.)",
                "【登場時】【進化時】ターン終了まで、自分のデジモン1体は≪Sアタック+1≫（このデジモンがチェックする枚数+1）を得て、自分のテイマーの色2色ごとに、DP+2000。",
                "【登場時】【進化時】在回合結束前，我方1隻數碼寶貝獲得《S攻擊+1》（此數碼寶貝進行確認的張數+1），我方馴獸師每有2種顏色，DP值+2000。",
                "【登场时】【进化时】直到回合结束为止，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定的张数+1）效果，且我方的驯兽师每有2种颜色，DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| pump_one_of_yours(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| pump_one_of_yours(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::st20_04::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[INHERITED_ALLIANCE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [ADVENTURE] base whose colour (blue) is NOT Garudamon's — proves the trait line
    // carries `color: None` (any colour qualifies, only level + trait gate it).
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Basefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A cheap [ADVENTURE] Digimon to trigger the shared box by being played.
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less Digimon: playing it must NOT fire the shared box (and must not burn its OPT).
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Two-colour [ADVENTURE] Tamers (Red/Green + Yellow/Black → 4 distinct colours total).
    static TAMER_RG: CardDef = CardDef {
        number: "T-TRG",
        name: "Tamer RG",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Green],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static TAMER_YB: CardDef = CardDef {
        number: "T-TYB",
        name: "Tamer YB",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Trait-line digivolve (Lv.4 w/[ADVENTURE]: cost 3, colour-agnostic) + [When Digivolving]:
    // the ONE chosen Digimon gets BOTH ＜Security A. +1＞ and +2000 DP per 2 Tamer colours
    // (2 two-colour Tamers → 4 distinct colours → +4000).
    #[test]
    fn digivolves_via_trait_line_and_pumps_both_halves() {
        let reg = Registry::new(vec![&CARD, &BASE4, &TAMER_RG, &TAMER_YB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["T-B4"]), // blue Lv.4 [ADVENTURE] — the colour-agnostic source
            inst(2, &["T-TRG"]),
            inst(3, &["T-TYB"]),
        ];
        g.players[0].hand = vec!["ST20-04".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The [When Digivolving] pump pick: the (now Garudamon) instance itself.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 2, "the trait line costs 3");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "＜Security A. +1＞ granted for the turn"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "7000 + 2000 per 2 of the 4 distinct Tamer colours = +4000"
        );
        assert_eq!(c.players[0].hand.len(), 1, "the §8-1-3 digivolve draw");
    }

    // 0 Tamer colours: the DP half is +0 but ＜Security A. +1＞ still lands ("gains ＜Security
    // A. +1＞, AND … gets +2000 DP" — the keyword is not conditioned on the colour count).
    #[test]
    fn on_play_zero_colors_still_grants_security_attack() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST20-04".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![50])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 50, Property::SecurityAttack(1)),
            "the keyword half lands even with 0 Tamer colours"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 50),
            7000,
            "no DP modifier with 0 colours"
        );
    }

    // The shared box: playing another [ADVENTURE] Digimon grants ＜Alliance＞ and offers the
    // optional attack (resolved via `Op::ForceAttack`); a second [ADVENTURE] play the same turn
    // does NOT fire it again ([Once Per Turn] across the dual event).
    #[test]
    fn shared_box_alliance_then_force_attack_and_opt() {
        let reg = Registry::new(vec![&CARD, &ADV3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["ST20-04"])]; // the listener; may attack
        g.players[0].hand = vec!["T-ADV3".into(), "T-ADV3".into()];
        g.players[1].battle = vec![{
            let mut i = inst(9, &["T-FOE"]); // a suspended attack target (3000 DP)
            i.suspended = true;
            i
        }];
        let mut e = Engine::new(g, &reg);
        let mut seen: Vec<Option<PromptText>> = Vec::new();
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    seen.push(label);
                    e.answer_choice(Answer::Bool(true)) // attack gate: yes
                }
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&ADVENTURE_ALLIANCE_PICK) =>
                {
                    seen.push(label);
                    // Grant ＜Alliance＞ to the just-played Digimon (iid 50), keeping the
                    // attacker's own attack flow free of the ＜Alliance＞ suspend offer.
                    e.answer_choice(Answer::Iids(vec![50]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&ADVENTURE_ATTACKER_PICK) =>
                {
                    seen.push(label);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // ForceAttack target choice: [Player, Digimon(9)] → index 1 = the Digimon.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            seen,
            vec![
                Some(ADVENTURE_ALLIANCE_PICK.text().clone()),
                Some(ADVENTURE_ATTACKER_PICK.text().clone()),
            ],
            "mandatory Alliance pick, then optional attacker pick"
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 50, Property::Alliance),
            "the played Digimon gained ＜Alliance＞ for the turn"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the forced attack deleted the 3000-DP target"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the forced attack suspended the attacker (§11-2)"
        );
        // [Once Per Turn]: a second [ADVENTURE] play this turn raises NO decision at all.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "the dual-event OPT must not fire twice in one turn"
        );
    }

    // Q4699: a non-ADVENTURE play still offers the independent attack. Declining that
    // optional activation leaves the later ADVENTURE trigger available.
    #[test]
    fn non_adventure_play_offers_independent_attack_and_decline_preserves_opt() {
        let reg = Registry::new(vec![&CARD, &ADV3, &PLAIN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["ST20-04"])];
        g.players[0].hand = vec!["T-PLN3".into(), "T-ADV3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "a trait-less play still offers the independent attack"
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(ADVENTURE_ATTACKER_PICK.text())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Alliance
        ));
        // The later [ADVENTURE] play still fires (OPT not burnt by the gated-out trigger).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the box fires for the ADVENTURE play"
        );
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the attack
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&ADVENTURE_ALLIANCE_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected {other:?}"),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Alliance),
            "Garudamon itself gained ＜Alliance＞; the attack was declined"
        );
    }

    // Cross-card integration: ST20-03 Birdramon's [On Play] free digivolve (it Blast-digivolves
    // ITSELF into an [ADVENTURE] hand card when your [ADVENTURE] Tamers have 3+ total colors)
    // emits `Event::Digivolved`, which fires ST20-04's shared box → ＜Alliance＞ + the optional
    // attack, resolved via `Op::ForceAttack` against the suspended opponent Digimon.
    #[test]
    fn birdramon_free_digivolve_triggers_shared_box() {
        let st20_03 = crate::cards::card("ST20-03").expect("ST20-03 registered");
        let reg = Registry::new(vec![&CARD, st20_03, &TAMER_RG, &TAMER_YB, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["ST20-04"]), // the listener — the only able attacker
            inst(2, &["T-TRG"]),   // [ADVENTURE] Tamers: 4 distinct colours ≥ 3
            inst(3, &["T-TYB"]),
        ];
        g.players[1].battle = vec![{
            let mut i = inst(9, &["T-FOE"]); // a suspended attack target (3000 DP)
            i.suspended = true;
            i
        }];
        // Play Birdramon (iid 50); its free digivolve then takes the ST20-04 copy from hand
        // (Birdramon is Lv.4 [ADVENTURE] → satisfies ST20-04's trait line; cost waived).
        g.players[0].hand = vec!["ST20-03".into(), "ST20-04".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // Birdramon's "you may digivolve" gate + the shared box's attack gate.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Birdramon's hand-card pick (only the ST20-04 copy qualifies).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&ADVENTURE_ATTACKER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The new top's [When Digivolving] pump and the box's Alliance pick both land
                // on the evolved instance (iid 50).
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&ADVENTURE_ALLIANCE_PICK)
                        || label.as_ref() == Some(&PUMP_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![50]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Any other (Birdramon-side) instance pick: its only subject is itself.
                    let first = options.first().copied().unwrap_or(50);
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                // ForceAttack target choice: [Player, Digimon(9)] → index 1 = the Digimon
                // (keeping the game running so every queued trigger still resolves).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                // Picker: resolve in default queue order, asking each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let evolved = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 50)
            .expect("evolved");
        assert_eq!(
            evolved.stack_top().map(String::as_str),
            Some("ST20-04"),
            "Birdramon Blast-digivolved into the hand ST20-04 (cost waived, line enforced)"
        );
        assert!(
            crate::has_keyword(c, &reg, 50, Property::Alliance),
            "the shared box fired off the Digivolved event and granted ＜Alliance＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 50),
            13000,
            "7000 + the pump's 4000 (4 Tamer colours) + Birdramon's inherited [Your Turn] \
             +2000 now that ST20-03 is a digivolution card under the new top"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the box's forced attack deleted the suspended 3000-DP target"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the forced attacker suspended on declaration (§11-2)"
        );
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
