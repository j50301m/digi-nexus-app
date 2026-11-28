//! ST23-08 Monarchlizamon（モナークリザモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Cyborg / Glowing Dawn / BEATBREAK], Data.
//! Digivolve: Green Lv.4: Cost 3 / [Special Digivolution Condition] [Digivolve] Lv.4
//!   w/[Glowing Dawn] trait: Cost 3 (both lines listed; the trait line is colour-free).
//! Effect: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!           Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//!         [On Play] [When Digivolving] This Digimon gets +3000 DP until your opponent's turn
//!           ends. Then, if it's your turn, by trashing the bottom face-down card from under
//!           any of your Tamers, you may play or use 1 [Glowing Dawn] trait card from your
//!           hand with the cost reduced by 3.
//! Inherited: [End of Attack] [Once Per Turn] By trashing the bottom face-down card from under
//!           any of your Tamers, this [Glowing Dawn] trait Digimon unsuspends.
//! Security: (none)
//!
//! The ST23-04 mirror (oracle-verified: the Then-half and the inherited box are word-for-word
//! identical in en AND ja — only the first half differs, -5000 to an opponent there vs the
//! self +3000 here).
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

// [On Play] [When Digivolving]: the unconditional self +3000 (until the OPPONENT'S turn ends),
// then the Then-half.
static PUMP_THEN_GLOWING_DAWN_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        if let Some(host) = ctx.self_iid.clone() {
            ops.push(Op::ModifyDp {
                iid: host,
                delta: 3000,
                // "until your opponent's turn ends" — computed from the live turn (the box can
                // fire on either turn), NEVER a hardcoded Duration.
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(ops)
    },
    next: &Capture::new(
        |_, _| Ok(Some(&crate::card_query::catalog::st23_08::TRAIT_EXACT_1)),
        &GLOWING_DAWN_COST_STAGES,
    )
    .stage(),
};

pub static CARD: CardDef = CardDef {
    number: "ST23-08",
    name: "モナークリザモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition]: Lv.4 w/[Glowing Dawn] trait, any colour.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    properties: &[Property::Alliance],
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
                "[On Play] [When Digivolving] This Digimon gets +3000 DP until your opponent's turn ends. Then, if it's your turn, by trashing the bottom face-down card from under any of your Tamers, you may play or use 1 [Glowing Dawn] trait card from your hand with the cost reduced by 3.",
                "【登場時】【進化時】相手のターン終了まで、このデジモンをDP+3000。その後、自分のターンなら、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つカード1枚を支払うコスト-3で登場/使用できる。",
                "【登場時】【進化時】在對方回合結束前，此數碼寶貝的DP值+3000。之後，若是我方回合，從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方手牌中，1張擁有「灼熱黎明」特徵的卡片耗費消耗值-3即可登場/使用。",
                "【登场时】【进化时】直到对方的回合结束为止，此数码宝贝的DP+3000。此后，若在我方的回合中，则可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的手牌中，以需支付的费用-3登场/使用1张拥有“光辉黎明”特征的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターン1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By trashing the bottom face-down card from under any of your Tamers, this [Glowing Dawn] trait Digimon unsuspends.",
                "【アタック終了時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、特徴「グローイングドーン」を持つこのデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將擁有「灼熱黎明」特徵的此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将拥有“光辉黎明”特征的此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PUMP_THEN_GLOWING_DAWN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PUMP_THEN_GLOWING_DAWN_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &Capture::new(
                    |_, _| Ok(Some(&crate::card_query::catalog::st23_08::TRAIT_EXACT_1)),
                    &GLOWING_DAWN_EOA_STAGES,
                )
                .stage(),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.4 digivolution base for the colour line.
    static T_BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static T_TAM: CardDef = CardDef {
        number: "T-TAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The stored face-down filler — NOT [Glowing Dawn] (keeps ST23-12's recall silent).
    static T_STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] top for the inherited box.
    static T_GDTOP: CardDef = CardDef {
        number: "T-GDTOP",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static T_VIC: CardDef = CardDef {
        number: "T-VIC",
        name: "Victmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static T_FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn stocked_tamer(iid: crate::Iid, stored: &[&str]) -> Instance {
        let mut i = inst(iid, &["T-TAM"]);
        i.set_stored_facedown(stored.iter().map(|c| c.to_string()).collect());
        i
    }

    fn registry() -> Registry {
        let st23_12 = crate::cards::card("ST23-12").expect("ST23-12 authored in this set");
        Registry::new(vec![
            &CARD, st23_12, &T_BASE4, &T_TAM, &T_STORE, &T_GDTOP, &T_VIC, &T_FILL,
        ])
    }

    fn drive_to_idle(e: &mut Engine<'_>, mut r: StepResult) {
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
    }

    // [On Play] on the OWN turn: +3000 rides UntilNextTurn — it survives the hand-over,
    // still applies during the whole opponent turn, and expires when THAT turn ends.
    #[test]
    fn pump_lasts_until_the_opponents_turn_ends() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-08".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        // No stocked Tamer and no GD hand card → the Then-half asks nothing.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 50), 10000, "7000 + 3000");
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 50)
            .expect("played");
        assert!(!me.buffs().is_empty());
        assert!(
            me.buffs()
                .iter()
                .all(|b| matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "fired on the own turn → lasts until the OPPONENT'S turn ends"
        );
        // Hand the turn to the opponent: the pump still applies on their whole turn.
        let r = e.act(Action::Pass);
        drive_to_idle(&mut e, r);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 50),
            10000,
            "still pumped during the opponent's turn"
        );
        // The opponent's turn ends: the buff expires.
        let r = e.act(Action::Pass);
        drive_to_idle(&mut e, r);
        assert_eq!(e.committed().turn, 0);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 50),
            7000,
            "expired at the end of the opponent's turn"
        );
    }

    // [When Digivolving] happy path: digivolve over the green Lv.4 (cost 3, §8-1-3 draw), the
    // self pump lands on the digivolved instance, then the Then-half plays ST23-12 at 3 − 3 = 0.
    #[test]
    fn when_digivolving_pumps_and_then_plays_gd_card_discounted() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE4"]));
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        g.players[0].hand = vec!["ST23-08".into(), "ST23-12".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("trash gate")
                .prompt
                .processing_label
                .as_ref(),
            Some(GLOWING_DAWN_TRASH_GATE.text())
        );
        assert_eq!(
            crate::effective_dp(e.game(), &reg, 1),
            10000,
            "the first processing lands before choosing the stored-card cost"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("play choice").kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 7, "digivolve cost 3; ST23-12 played at 3 − 3 = 0");
        assert_eq!(c.players[0].deck.len(), 2, "§8-1-3 draw");
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "7000 + 3000 on the new top"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card was the cost"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["ST23-12"]),
            "ST23-12 entered play"
        );
    }

    // Inherited [End of Attack] (the ST23-04 mirror): under a GD top, pay the stored-card
    // trash → the attacker unsuspends.
    #[test]
    fn inherited_end_of_attack_unsuspends_by_trashing_stored() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["ST23-08", "T-GDTOP"]));
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        let mut t = inst(2, &["T-VIC"]);
        t.suspended = true;
        g.players[1].battle.push(t);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(GLOWING_DAWN_EOA_GATE.text())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!atk.suspended, "unsuspended by the paid effect");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card paid the cost"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-STORE"));
    }
}
