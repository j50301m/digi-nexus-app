//! BT18-042 MagnaGarurumon（マグナガルルモン） — Digimon / Yellow·Purple·Black / Lv.6 / DP 13000 / play cost 13 / Hybrid /
//!   Variable / [Cyborg].
//! Digivolve: Yellow·Purple·Black Lv.5: Cost 5 (a colour list in ONE requirement slot is an OR,
//!   Q2965/Q939 — yellow OR purple OR black) PLUS (spirit, named): [Koji Minamoto] w/5
//!   [Hybrid] trait cards under: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] [Koji Minamoto] w/5 [Hybrid] trait cards under:
//!           Cost 5
//!         [When Digivolving] [End of Opponent's Turn] [Once Per Turn] By placing 1 Digimon card from
//!           this Digimon's digivolution cards as the bottom security card, delete all of your
//!           opponent's Digimon with the same level as the placed card.
//!         [All Turns] [Once Per Turn] When Digimon attack, by adding your top security card to the
//!           hand, this Digimon unsuspends.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2966 — can digivolve for cost 5 even with MORE than 5 [Hybrid] cards under [Koji Minamoto]
//!   (the gate is ≥5). Q2967 — the [All Turns] effect triggers on EITHER player's attack. Q6608-6613 —
//!   spirit-from-Tamer semantics (the Tamer is NOT a digivolving Digimon; bonus draw happens; can't
//!   attack the turn the Tamer was played).
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_042::PLACE_GATE;
use crate::decision::prompt::catalog::bt18_042::PLACE_PICK;
use crate::decision::prompt::catalog::bt18_042::UNSUSPEND_GATE;

fn is_hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_042::TRAIT_EXACT_1.matches(&d)
}

/// N3 body `[When Digivolving]`/`[End of Opponent's Turn][OPT]`: place 1 Digimon under-card of SELF as
/// the bottom security card, then delete all opponent Digimon of that card's level.
static PLACE_SECURITY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceDigivolutionOnSecurity {
        count: CostCardCount::Exact(1),
        host: CostPlacementHost::This,
        accept: |d| d.printed_card_type() == CardType::Digimon,
        prompt: &PLACE_PICK,
        bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let placed_level = input
            .paid()
            .and_then(|paid| paid.applied().moved_card(0))
            .and_then(|card| ctx.registry.get(card))
            .map_or(CardNumber::ABSENT, |d| d.printed_level());
        if !placed_level.exists() {
            return Ok(Outcome::Nothing);
        }
        let targets = ctx.all_digimons(
            Filter::opponent_digimon()
                .min_level(placed_level)
                .max_level(placed_level),
        );
        Ok(Outcome::Sequence(
            Simultaneous::Delete { targets }.into_ops(),
        ))
    }),
});

/// effect[1]/[2] `[All Turns][OPT]` (broadcast on either player's attack, Q2967): by adding your top
/// security card to the hand, this Digimon unsuspends.
static WHEN_ANY_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-042",
    name: "マグナガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple, Color::Black],
    form: Form::Hybrid,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    digivolve: &[
        // Printed cost-area line, official EN "Digivolve Cost 1: YellowPurpleBlack 5 from Lv.5". A
        // colour list in ONE requirement slot is an OR (Q2965/Q939,), so it is three
        // lines, not one `colors: &[..]` AND. All three are real digivolve lines, alongside the N2
        // named-Tamer line below (split this into Purple/Black but dropped Yellow; restored).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    play_cost: CardNumber::new(13),
    // N2: spirit onto a [Koji Minamoto] with ≥5 [Hybrid] cards under it, treated as a Lv.6 Digimon,
    // for a fixed memory cost of 5 — a SECOND way in, alongside the printed colour lines above.
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 6,
        },
        names: &["源輝二"],

        cost: SpiritCost::Memory(5),
        min_under_cards: 5,
        under_pred: Some(is_hybrid_card),
        ..SpiritEvolution::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Opponent's Turn] [Once Per Turn]",
                "【進化時】【相手のターン終了時】[ターンに1回]",
                "【進化時】【對方回合結束時】［每回合1次］",
                "【进化时】【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Opponent's Turn] [Once Per Turn] By placing 1 Digimon card from this Digimon's digivolution cards as the bottom security card, delete all of your opponent's Digimon with the same level as the placed card.",
                "【進化時】【相手のターン終了時】[ターンに1回]このデジモンの進化元から、デジモンカード1枚をセキュリティの下に置くことで、置いたカードと同じLv.の相手のデジモン全てを消滅させる。",
                "【進化時】【對方回合結束時】［每回合1次］從此數碼寶貝的進化元中，將1張數碼寶貝卡放置在安全區下面，並消滅對方全數Lv.和放置的卡片相同的數碼寶貝。",
                "【进化时】【对方的回合结束时】[每回合1次]可从此数码宝贝的进化源中，将1张数码宝贝卡牌置于安防区最下方，并消灭对方所有与被放置卡牌Lv.数值相同的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Digimon attack, by adding your top security card to the hand, this Digimon unsuspends.",
                "【お互いのターン】[ターンに1回]デジモンがアタックしたとき、自分のセキュリティを上から1枚手札に加えることで、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］數碼寶貝攻擊時，從我方安全區最上面將1張卡片加入手牌，並將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当数码宝贝进行攻击时，可将我方安防区最上方的1张卡牌加入手牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PLACE_SECURITY_STAGES,
        };
        static BOX_1: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ANY_ATTACK_UNSUSPEND_STAGES,
        };
        &[
            // N3 body — fires at [When Digivolving] OR [End of Opponent's Turn], one [Once Per Turn] quota.
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::EndOfOpponentTurn),
            // [All Turns][OPT] — broadcast on either player's attack (Q2967), one [Once Per Turn] quota.
            BOX_1.at(When::WhenYouAttack),
            BOX_1.at(When::WhenOpponentAttacks),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KOJI: CardDef = CardDef {
        number: "T-KOJI",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 Digimon (the same level as the [Hybrid] under-card placed → deleted).
    static OPP_LV4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Lv.5 Digimon (a DIFFERENT level → survives).
    static OPP_LV5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // N2 spirit: digivolve onto a [Koji Minamoto] with ≥5 [Hybrid] cards under it (cost 5), then the N3
    // [When Digivolving] box places a [Hybrid] (Lv.4) under-card as bottom-security and deletes all
    // opponent Lv.4 Digimon (the Lv.5 one survives).
    #[test]
    fn n2_spirit_then_n3_place_and_delete_same_level() {
        let reg = Registry::new(vec![&CARD, &KOJI, &HYBRID, &FILL, &OPP_LV4, &OPP_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 40;
        // A [Koji Minamoto] Tamer with 5 [Hybrid] cards under it (the top is the Tamer).
        g.players[0].battle.push(inst(
            1,
            &["T-HY", "T-HY", "T-HY", "T-HY", "T-HY", "T-KOJI"],
            false,
        ));
        g.players[0].hand = vec!["BT18-042".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].security = vec!["T-FILL".into()];
        // Opponents: a Lv.4 (deleted) and a Lv.5 (survives — different level).
        g.players[1].battle.push(inst(20, &["T-O4"], false));
        g.players[1].battle.push(inst(21, &["T-O5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the N3 cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick a [Hybrid] under-card (Lv.4)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-042"),
            "MagnaGarurumon spirit-evolved onto Koji (≥5 [Hybrid] under)"
        );
        // The placed Lv.4 [Hybrid] card sits at the security BOTTOM, face down.
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-HY"),
            "a [Hybrid] under-card placed at the security bottom"
        );
        // All opponent Lv.4 Digimon deleted; the Lv.5 survives.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "opponent Lv.5 survives (different level)"
        );
    }

    // Without 5 [Hybrid] cards under [Koji Minamoto], the spirit line is NOT legal (the digivolve is a
    // no-op).
    #[test]
    fn n2_spirit_blocked_without_5_hybrid() {
        let reg = Registry::new(vec![&CARD, &KOJI, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 40;
        // Only 4 [Hybrid] cards under → below the ≥5 gate.
        g.players[0]
            .battle
            .push(inst(1, &["T-HY", "T-HY", "T-HY", "T-HY", "T-KOJI"], false));
        g.players[0].hand = vec!["BT18-042".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-KOJI"),
            "the spirit line is illegal with only 4 [Hybrid] cards under (≥5 required)"
        );
    }

    // effect[1] [End of Opponent's Turn][OPT]: same N3 body, driven at the end of the opponent's turn.
    #[test]
    fn end_of_opponent_turn_places_and_deletes_same_level() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &OPP_LV4, &OPP_LV5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn → end-of-opponent-turn fires for p0
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 0;
        g.next_iid = 40;
        // MagnaGarurumon already on the field with a [Hybrid] Lv.4 digivolution card under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-HY", "BT18-042"], false));
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-O4"], false));
        g.players[1].battle.push(inst(21, &["T-O5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-HY"),
            "the [Hybrid] under-card placed at the security bottom"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "opponent Lv.5 survives (different level)"
        );
    }

    // effect[3] [When Opponent Attacks][OPT]: same "unsuspend via security cost" body, driven by the
    // OPPONENT attacking (Q2967 — either player's attack).
    #[test]
    fn unsuspends_when_opponent_attacks() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — their Digimon attacks
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        let mut magna = inst(1, &["BT18-042"], true); // SUSPENDED
        magna.entered_turn = 0;
        g.players[0].battle.push(magna);
        g.players[0].security = vec!["T-FILL".into()];
        let mut attacker = inst(20, &["T-O4"], false);
        attacker.entered_turn = 0;
        g.players[1].battle.push(attacker);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "MagnaGarurumon unsuspended when the opponent attacked"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the top security card was added to the hand (the cost)"
        );
    }

    // §15-7-5: an ALREADY-unsuspended MagnaGarurumon is an empty benefit — the cost's gate is still
    // offered, the security card is really added, and no "processing condition unmet" is reported.
    #[test]
    fn the_unsuspend_gate_is_offered_when_the_carrier_is_already_unsuspended() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        let mut magna = inst(1, &["BT18-042"], false); // NOT suspended
        magna.entered_turn = 0;
        g.players[0].battle.push(magna);
        let mut attacker = inst(2, &["T-FILL"], false);
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-O4"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&UNSUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&UNSUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the unsuspend gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [All Turns][OPT]: when an attack happens (here the controller's own Digimon attacks), a SUSPENDED
    // MagnaGarurumon may add its top security to hand to unsuspend.
    #[test]
    fn unsuspends_on_attack_by_adding_top_security() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // A separate attacker (iid 2) so MagnaGarurumon (iid 1, suspended) triggers via WhenYouAttack.
        let mut magna = inst(1, &["BT18-042"], true); // SUSPENDED
        magna.entered_turn = 0;
        g.players[0].battle.push(magna);
        let mut attacker = inst(2, &["T-FILL"], false);
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-O4"], true)); // a suspended Digimon target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "MagnaGarurumon unsuspended on the attack"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the top security card was added to the hand (the cost)"
        );
    }

    // Regression (§4-19-1): the placed Digimon under-card can be an ACE — its ＜Overflow (-4)＞
    // must fire exactly once as it moves from under a card to security
    // (`place_digivolution_card_on_security` used to skip the choke entirely). Memory 10 →
    // pay 5 → 5 → Overflow → 1; every transition is far from the ±10 clamp.
    #[test]
    fn n3_placed_ace_under_card_fires_overflow() {
        let ace = crate::cards::card("BT21-051").expect("BT21-051 registered");
        let reg = Registry::new(vec![&CARD, &KOJI, &HYBRID, &FILL, &OPP_LV4, ace]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 40;
        // [Koji Minamoto] with 5 [Hybrid] cards (the spirit gate) + the ACE under it.
        g.players[0].battle.push(inst(
            1,
            &["T-HY", "T-HY", "T-HY", "T-HY", "T-HY", "BT21-051", "T-KOJI"],
            false,
        ));
        g.players[0].hand = vec!["BT18-042".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].security = vec!["T-FILL".into()];
        // A Lv.4 opponent — a different level from the placed Lv.6 ACE, so it survives.
        g.players[1].battle.push(inst(20, &["T-O4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the N3 cost
                DecisionKind::ChooseCards { options, .. } => {
                    // Pick the ACE among the Digimon under-card faces.
                    let ix = options.iter().position(|c| c == "BT21-051").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![ix]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("BT21-051"),
            "the ACE was placed as the bottom security card"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.4 opponent survives (different level from the placed Lv.6)"
        );
        assert_eq!(
            c.memory, 1,
            "pay 5 (10→5) then ＜Overflow (-4)＞ once (5→1)"
        );
        let mem: Vec<i32> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect();
        assert_eq!(
            mem,
            vec![5, 1],
            "one pay + exactly ONE Overflow MemoryChanged"
        );
    }

    // -429: the printed cost-area line is "Yellow/Purple/Black 5 from Lv.5", and a colour
    // list in ONE requirement slot is an OR — each colour qualifies a Lv.5 source on its own.
    // Yellow was the one dropped when the line was first split into per-colour lines.
    #[test]
    fn digivolves_from_a_yellow_purple_or_black_lv5() {
        static YELLOW5: CardDef = CardDef {
            number: "T-Y5",
            name: "Yellow5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PURPLE5: CardDef = CardDef {
            number: "T-P5",
            name: "Purple5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static BLACK5: CardDef = CardDef {
            number: "T-K5",
            name: "Black5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        // A fourth colour: on no line, so still refused.
        static RED5: CardDef = CardDef {
            number: "T-R5",
            name: "Red5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILL, &YELLOW5, &PURPLE5, &BLACK5, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].battle.push(inst(2, &["T-P5"], false));
        g.players[0].battle.push(inst(3, &["T-K5"], false));
        g.players[0].battle.push(inst(4, &["T-R5"], false));
        g.players[0].hand = vec!["BT18-042".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        for target in [1, 2, 3] {
            assert!(
                legal.contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target
                }),
                "Lv.5 iid {target} is on the printed Yellow/Purple/Black line"
            );
        }
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 4
            }),
            "a red Lv.5 is on no printed line"
        );
    }
}
