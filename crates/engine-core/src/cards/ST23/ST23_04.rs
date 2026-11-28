//! ST23-04 Murasamemon（ムラサメモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Beastkin / Glowing Dawn / BEATBREAK], Virus.
//! Digivolve: Yellow Lv.4: Cost 3 / [Special Digivolution Condition] [Digivolve] Lv.4
//!   w/[Glowing Dawn] trait: Cost 3 (both lines listed; the trait line is colour-free).
//! Effect: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!           Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//!         [On Play] [When Digivolving] 1 of your opponent's Digimon gets -5000 DP for the
//!           turn. Then, if it's your turn, by trashing the bottom face-down card from under
//!           any of your Tamers, you may play or use 1 [Glowing Dawn] trait card from your
//!           hand with the cost reduced by 3.
//! Inherited: [End of Attack] [Once Per Turn] By trashing the bottom face-down card from under
//!           any of your Tamers, this [Glowing Dawn] trait Digimon unsuspends.
//! Security: (none)
//!
//! - ＜Alliance＞ is the printed icon (`Property::Alliance`); the attack-time suspend/DP flow is
//!   engine-owned.
//! - effect[0]/[1] (same run): the -5000 is UNCONDITIONAL and mandatory (ja「ターン終了まで、
//!   相手のデジモン1体をDP-5000。」); with no opponent Digimon only that half is skipped. The
//!   Then-half (ja「その後、自分のターンなら、…破棄することで、…登場/使用できる。」) is an
//!   independent following sentence: 「自分のターンなら」 reads the LIVE turn — an [On Play] can
//!   resolve on the OPPONENT'S turn (e.g. played by a [Security] effect), so the gate must not
//!   be assumed true (spec 備註). 「〜することで」 is the §15-7 cost
//!   (`trash_facedown_under_tamer_gated`); paying it opens the discounted play/use
//!   (`gated_play_or_use_discounted`, cost −3, ANY card type with the trait — ja「カード1枚」,
//!   not デジモンカード).
//! - inherited [End of Attack] [Once Per Turn] (a self-trigger on the attacker's stack, the
//!   ST22-04 precedent): "this [Glowing Dawn] trait Digimon" is a trait guard on the HOST — its
//!   CURRENT top must carry the trait. The same §15-7 trash cost, then `Op::Unsuspend` on the
//!   host; declined / unpayable / guard fails ⇒ `Outcome::Nothing`, so the [Once Per Turn] is not
//!   spent. §15-7-5: both costs are offered whenever payable — nothing to play, or an
//!   already-unsuspended host, only makes the half after the cost do nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_04::DEBUFF_PICK;
// [On Play] [When Digivolving]: the mandatory -5000 debuff, then the Then-half. With no
// opponent Digimon only the debuff is skipped — the ja「その後、…」 is an independent
// following sentence, so the Then-half still processes.
static DEBUFF_THEN_GLOWING_DAWN_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops = Vec::new();
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        {
            ops.push(Op::ModifyDp {
                iid: target,
                delta: -5000,
                duration: Duration::ThisTurn, // "for the turn" — whichever turn the box fires on
            });
        }
        Ok(ops)
    },
    next: &Capture::new(
        |_, _| Ok(Some(&crate::card_query::catalog::st23_04::TRAIT_EXACT_1)),
        &GLOWING_DAWN_COST_STAGES,
    )
    .stage(),
};

pub static CARD: CardDef = CardDef {
    number: "ST23-04",
    name: "ムラサメモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        crate::TypeTrait::BEASTKIN,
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, if it's your turn, by trashing the bottom face-down card from under any of your Tamers, you may play or use 1 [Glowing Dawn] trait card from your hand with the cost reduced by 3.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-5000。その後、自分のターンなら、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つカード1枚を支払うコスト-3で登場/使用できる。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-5000。之後，若是我方回合，從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方手牌中，1張擁有「灼熱黎明」特徵的卡片耗費消耗值-3即可登場/使用。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-5000。此后，若在我方的回合中，则可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的手牌中，以需支付的费用-3登场/使用1张拥有“光辉黎明”特征的卡牌。",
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
                stages: &DEBUFF_THEN_GLOWING_DAWN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEBUFF_THEN_GLOWING_DAWN_STAGES,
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
                    |_, _| Ok(Some(&crate::card_query::catalog::st23_04::TRAIT_EXACT_1)),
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
    static T_TAM: CardDef = CardDef {
        number: "T-TAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The stored face-down / trash filler — deliberately NOT [Glowing Dawn], so ST23-12's
    // [On Play] recall stays silent after the cost trash in the happy-path test.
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
    // A [Glowing Dawn] top for the inherited box (Murasamemon digivolved into a GD Ultimate).
    static T_GDTOP: CardDef = CardDef {
        number: "T-GDTOP",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A NON-GD top — the inherited trait guard must keep the box silent under it.
    static T_TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static T_ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Security canary: its [Security] effect plays the defender's hand[0] for free — the
    // realistic "an [On Play] resolves on the opponent's turn" route (spec 備註).
    static T_SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Security Play",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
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
            &CARD, st23_12, &T_VIC, &T_TAM, &T_STORE, &T_GDTOP, &T_TOP, &T_ATK, &T_SEC, &T_FILL,
        ])
    }

    // [On Play] happy path on the own turn: the mandatory -5000 pick (ThisTurn), then the
    // §15-7 trash cost, then ST23-12 (GD, play cost 3) is played with the cost reduced by 3
    // — i.e. for 0.
    #[test]
    fn on_play_debuffs_and_then_plays_gd_card_discounted() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-04".into(), "ST23-12".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        g.players[1].battle.push(inst(2, &["T-VIC"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("debuff pick").prompt.label.as_ref(),
            Some(DEBUFF_PICK.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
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
            crate::effective_dp(e.game(), &reg, 2),
            2000,
            "the first processing lands before choosing the stored-card cost"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        // One stocked Tamer → no Tamer pick; straight to the discounted play/use gate.
        assert!(matches!(
            e.decision().expect("play choice").kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        match e.decision().expect("card pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["ST23-12".to_string()]);
            }
            other => panic!("unexpected decision {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "play cost 7 paid; ST23-12 played at 3 − 3 = 0");
        assert_eq!(crate::effective_dp(c, &reg, 2), 2000, "7000 - 5000");
        let vic = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("victim");
        assert!(
            vic.buffs()
                .iter()
                .all(|b| matches!(b.duration, crate::DurationData::ThisTurn)),
            "\"for the turn\" = the current turn"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the bottom stored card was the cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-STORE"),
            "the cost card landed in the trash"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["ST23-12"]),
            "ST23-12 entered play"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same debuff-then-discounted-play
    // body on the digivolve trigger (a plain Yellow Lv.4 base matches only the printed line).
    #[test]
    fn when_digivolving_debuffs_and_plays_gd_card_discounted() {
        static Y4: CardDef = CardDef {
            number: "T-Y4",
            name: "Yellow4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let st23_12 = crate::cards::card("ST23-12").expect("ST23-12 authored in this set");
        let reg = Registry::new(vec![
            &CARD, st23_12, &T_VIC, &T_TAM, &T_STORE, &T_GDTOP, &T_TOP, &T_ATK, &T_SEC, &T_FILL,
            &Y4,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        g.players[0].hand = vec!["ST23-04".into(), "ST23-12".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(2, &["T-VIC"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![2]),    // the -5000 DP target
                Answer::Iids(vec![5]),    // Pay with the stocked Tamer.
                Answer::Bool(true),       // …and take the discounted play
                Answer::Indices(vec![0]), // the [Glowing Dawn] card in hand
            ],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 2000, "7000 - 5000");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the bottom stored card was the cost"
        );
        assert_eq!(
            c.memory,
            10 - 3,
            "the printed Yellow Lv.4 line cost 3; ST23-12 was played at 3 − 3 = 0"
        );
    }

    // The Then-half's turn gate: an [On Play] resolving on the OPPONENT'S turn (here ST23-04
    // is played by a [Security] effect during their attack) gets the debuff but never offers
    // the trash/play step — even with a stocked Tamer AND a GD card in hand.
    #[test]
    fn security_play_on_opponents_turn_skips_the_then_block() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Memory is signed from player 0's perspective: on player 1's turn it must sit on
        // THEIR side (≤ 0) or `turn_should_end` makes the attack declaration illegal.
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-04".into(), "ST23-12".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(9, &["T-ATK"]));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("debuff pick").prompt.label.as_ref(),
            Some(DEBUFF_PICK.text()),
            "the -5000 half still fires"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![9])),
            StepResult::Idle,
            "turn gate: no trash/play questions on the opponent's turn"
        );
        let c = e.committed();
        assert_eq!(c.turn, 1, "still the opponent's turn");
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["ST23-04"]),
            "played from the security window"
        );
        assert_eq!(crate::effective_dp(c, &reg, 9), 1000, "6000 - 5000");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert_eq!(tamer.stored_facedown().len(), 1, "no cost was paid");
        assert_eq!(
            c.players[0].hand,
            vec!["ST23-12".to_string()],
            "the GD card stayed"
        );
    }

    // §15-7-2 fail-closed: no stocked Tamer → the trash cost is unpayable, so after the
    // debuff pick the Then-half asks nothing (the helper skips silently).
    #[test]
    fn then_block_skips_without_a_stocked_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-04".into(), "ST23-12".into()];
        g.players[0].battle.push(inst(5, &["T-TAM"])); // a Tamer with NOTHING stored
        g.players[1].battle.push(inst(2, &["T-VIC"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle,
            "no Then-half questions"
        );
        let c = e.committed();
        assert_eq!(c.memory, 3, "only the play cost was paid");
        assert_eq!(c.players[0].hand, vec!["ST23-12".to_string()]);
    }

    // §15-7-5 (ruling 99): a stocked Tamer but NO [Glowing Dawn] card in hand — the trash cost is
    // payable, so the gate IS asked. Saying yes really trashes the stored card (a player may want
    // it in the trash), the play half then finds nothing and is skipped, and the §15-7-2 "not
    // executed" line is NOT emitted — that sentence belongs to a cost that failed.
    #[test]
    fn the_trash_gate_is_offered_with_no_gd_card_to_play() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-04".into()];
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        g.players[1].battle.push(inst(2, &["T-VIC"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("trash gate")
                .prompt
                .processing_label
                .as_ref(),
            Some(GLOWING_DAWN_TRASH_GATE.text()),
            "the cost is payable, so the choice is offered"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::Idle,
            "the play half asks nothing — the hand holds no [Glowing Dawn] card"
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the cost really was paid"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-STORE"));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Inherited [End of Attack][OPT] under a GD top: pay the stored-card trash → the attacker
    // unsuspends; a SECOND attack the same turn gets no gate (the OPT is spent) even though a
    // stored card remains.
    #[test]
    fn inherited_end_of_attack_unsuspends_and_is_once_per_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["ST23-04", "T-GDTOP"]));
        g.players[0]
            .battle
            .push(stocked_tamer(5, &["T-STORE", "T-STORE"]));
        for iid in [2, 3] {
            let mut t = inst(iid, &["T-VIC"]);
            t.suspended = true;
            g.players[1].battle.push(t);
        }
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
        assert_eq!(tamer.stored_facedown().len(), 1, "one stored card paid");
        assert!(c.players[0].trash.iter().any(|x| x == "T-STORE"));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "11000 vs 7000"
        );
        // Second attack, same turn: the OPT is spent — no gate, stays suspended.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle,
            "no gate on the second attack"
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(atk.suspended, "the OPT was already used");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert_eq!(tamer.stored_facedown().len(), 1, "no second pay");
    }

    // The trait guard: under a NON-[Glowing Dawn] top, "this [Glowing Dawn] trait Digimon"
    // names nothing — the box never offers its gate.
    #[test]
    fn inherited_requires_a_glowing_dawn_top() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["ST23-04", "T-TOP"]));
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
            StepResult::Idle,
            "guard fails → no gate"
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(atk.suspended, "stays suspended");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert_eq!(tamer.stored_facedown().len(), 1, "nothing paid");
    }

    // box #1 [When Digivolving] (real drive): the same body off the printed Yellow Lv.4 cost-3 line.
    // The source carries no [Glowing Dawn] trait, so only ONE line matches (no mode choice).
    #[test]
    fn when_digivolving_debuffs_and_then_plays_gd_card_discounted() {
        // A plain Yellow Lv.4 source (no [Glowing Dawn]).
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let st23_12 = crate::cards::card("ST23-12").expect("ST23-12 authored in this set");
        let reg = Registry::new(vec![
            &CARD, st23_12, &T_VIC, &T_TAM, &T_STORE, &T_GDTOP, &T_TOP, &T_ATK, &T_SEC, &T_FILL,
            &SRC4,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        g.players[0].hand = vec!["ST23-04".into(), "ST23-12".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(2, &["T-VIC"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![2]),    // the mandatory -5000 pick
                Answer::Iids(vec![5]),    // Pay with the stocked Tamer.
                Answer::Bool(true),       // the discounted play/use gate
                Answer::Indices(vec![0]), // play ST23-12
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST23-04"),
            "the digivolve landed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            2000,
            "[When Digivolving] applied -5000 DP (7000 → 2000)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.stored_facedown().is_empty()),
            "the bottom stored card paid the cost"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["ST23-12"]),
            "ST23-12 entered play at 3 - 3 = 0"
        );
        assert_eq!(c.memory, 10 - 3, "only the digivolve cost 3 was paid");
    }
}
