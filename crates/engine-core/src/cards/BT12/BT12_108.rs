//! BT12-108 Super Eradication Attack（スーパージェノサイドアタック） — Black/Red Option, play cost 2.
//! Effect: While you have a level 6 Digimon with the [Machine] trait in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] Choose 1 of your Digimon with the [Machine] or [Cyborg] trait. Delete that Digimon
//!         and 1 of your opponent's Digimon with DP less than or equal to that Digimon's DP.
//! Inherited: (none)
//! Security: [Security] By trashing 1 card with the [Cyborg] or [Machine] trait from your hand, delete
//!         1 of your opponent's Digimon with a play cost less than or equal to the trashed card's play
//!         cost.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_108::OPP_PICK;
use crate::decision::prompt::catalog::bt12_108::SEC_COST_GATE;
use crate::decision::prompt::catalog::bt12_108::SEC_DELETE_PICK;
use crate::decision::prompt::catalog::bt12_108::SEC_TRASH_PICK;
use crate::decision::prompt::catalog::bt12_108::SELF_PICK;

/// "[Machine] or [Cyborg] in its traits" — the §A7 trait view.
fn machine_or_cyborg(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt12_108::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt12_108::TRAIT_EXACT_2.matches(&d)
}

/// `color_waiver`: while the controller has a Lv.6 [Machine]-trait Digimon in play.
fn lv6_machine_waiver(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| {
            d.is_digimon()
                && d.is_level(6)
                && crate::card_query::catalog::bt12_108::TRAIT_EXACT_1.matches(&d)
        })
    })
}

fn main_super_eradication(ctx: &Ctx) -> RunResult {
    // 1. Choose 1 of YOUR [Machine]/[Cyborg] Digimon.
    let your_mc = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| machine_or_cyborg(&d))
        })
        .collect::<Vec<_>>();
    if your_mc.is_empty() {
        return Ok(Outcome::Nothing); // no [Machine]/[Cyborg] of yours → skip
    }
    let Some(chosen) = ctx
        .pick_from_iids_prompt(your_mc, 1, 1, &SELF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // The cap = the chosen Digimon's EFFECTIVE DP (read now, before the deletes apply).
    let cap = ctx.game.dp(ctx.registry, &chosen);
    let mut ops: Vec<Op> = vec![Op::Delete { iid: chosen }];
    // 2. Delete 1 opponent Digimon with DP ≤ the chosen Digimon's DP.
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &OPP_PICK)?
    {
        ops.push(Op::Delete { iid });
    }
    Ok(Outcome::Sequence(ops))
}

const SECURITY_SUPER_ERADICATION_STAGES: EffectStage = EffectStage::If {
    condition: |_ctx, _| true,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SEC_COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, d| machine_or_cyborg(&d),
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &SEC_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let trashed_cost = input
                .paid()
                .and_then(|paid| paid.trashed_hand_cards(ctx.registry).next())
                .map_or(CardNumber::ABSENT, |card| card.play_cost());
            // Ruling 57 (2) — a DERIVED cap whose reference card has NO play cost: the numeric
            // comparison cannot be established, so NO card satisfies it (not 0, which would let a
            // real play-cost-0 Digimon through, and not infinity, which has no basis at all).
            // PROVENANCE: Derived from official distinction between absence and numeric play cost;
            // no direct card-specific Q&A located.
            let cap = trashed_cost;
            if !cap.exists() {
                return Ok(Outcome::Nothing);
            };
            let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(cap),
                false,
                &SEC_DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT12-108",
    name: "スーパージェノサイドアタック",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Red],
    play_cost: CardNumber::new(2),
    color_waiver: Some(lv6_machine_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose 1 of your Digimon with the [Machine] or [Cyborg] trait. Delete that Digimon and 1 of your opponent's Digimon with DP less than or equal to that Digimon's DP.",
                "【メイン】特徴に「マシーン型」か「サイボーグ型」を持つ自分のデジモン1体を選ぶ。そのデジモンのDP以下の相手のデジモン1体と選んだ自分のデジモンを消滅させる。",
                "【主要】選擇我方1隻擁有「機械型」或「生化型」特徴的數碼寶貝。消滅對方1隻DP值低於該數碼寶貝的數碼寶貝和我方選擇的數碼寶貝。",
                "【主要】选择我方1只拥有“机械型”或“改造型”特征的数码宝贝。消灭对方1只DP不高于该数码宝贝DP的数码宝贝和被选中的我方数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] By trashing 1 card with the [Cyborg] or [Machine] trait from your hand, delete 1 of your opponent's Digimon with a play cost less than or equal to the trashed card's play cost.",
                "【セキュリティ】自分の手札から、特徴に「サイボーグ型」か「マシーン型」を持つカード1枚を破棄することで、破棄したカードの登場コスト以下の相手のデジモン1体を消滅させる。",
                "【安全區】從我方手牌中，廢除1張擁有「生化型」或「機械型」特徴的卡片，並消滅對方1隻登場消耗值低於廢除卡片的數碼寶貝。",
                "【安防】可从我方的手牌中，丢弃1张拥有“改造型”或“机械型”特征的卡牌，并消灭对方1只登场费用不高于被丢弃卡牌的登场费用的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_super_eradication(ctx),
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &SECURITY_SUPER_ERADICATION_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §4-22 black+red colour fodder.
    static BR: CardDef = CardDef {
        number: "T-BR",
        name: "BlackRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Your [Machine] Digimon (DP 9000) — the delete-self + DP-cap source.
    static MACHINE: CardDef = CardDef {
        number: "T-MACH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static MACHINE6: CardDef = CardDef {
        number: "T-M6",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static FOE8K: CardDef = CardDef {
        number: "T-F8K",
        name: "Foe8kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE11K: CardDef = CardDef {
        number: "T-F11K",
        name: "Foe11kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A [Cyborg] hand card for the [Security] (printed play cost 5).
    static CYBORG5: CardDef = CardDef {
        number: "T-CY5",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // [Main]: choose your 9000-DP [Machine] → delete it + an opp ≤9000 (the 11000 is not a target).
    #[test]
    fn main_deletes_self_and_opp_within_dp() {
        let reg = Registry::new(vec![&CARD, &BR, &MACHINE, &FOE8K, &FOE11K]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-108".into()];
        g.players[0].battle.push(inst(1, &["T-BR"])); // §4-22 colour
        g.players[0].battle.push(inst(2, &["T-MACH"])); // your [Machine], 9000 DP
        g.players[1].battle.push(inst(10, &["T-F8K"])); // 8000 → deletable
        g.players[1].battle.push(inst(11, &["T-F11K"])); // 11000 → NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // choose your [Machine]
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "11000 DP > 9000 → not a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your [Machine] deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤9000 opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 opp survives"
        );
    }

    // [Main]: no [Machine]/[Cyborg] of yours → the whole effect is skipped.
    #[test]
    fn main_skips_without_your_machine_or_cyborg() {
        let reg = Registry::new(vec![&CARD, &BR, &FOE8K]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-108".into()];
        g.players[0].battle.push(inst(1, &["T-BR"])); // §4-22 but NOT [Machine]/[Cyborg]
        g.players[1].battle.push(inst(10, &["T-F8K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "nothing deleted"
        );
    }

    // Colour waiver: a Lv.6 [Machine] in play lets the Option be used without colour.
    #[test]
    fn color_waived_with_lv6_machine() {
        let reg = Registry::new(vec![&CARD, &MACHINE6]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-108".into()];
        // A green-only board would normally fail black/red — but the waiver is a Lv.6 [Machine].
        g.players[0].battle.push(inst(1, &["T-M6"])); // black Lv.6 [Machine]
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(sim.can_use_option(0, 0), "colour waived by Lv.6 [Machine]");
    }

    // [Security]: trash a cost-5 [Cyborg] → delete an opp with play cost ≤5 (the cost-6 is not valid).
    #[test]
    fn security_trashes_then_deletes_within_cost() {
        let reg = Registry::new(vec![&CARD, &BR, &CYBORG5, &FOE5, &FOE6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BR"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-F5"])); // play cost 5 → deletable
        g.players[1].battle.push(inst(11, &["T-F6"])); // play cost 6 → NOT deletable
        g.players[0].hand = vec!["T-CY5".into()]; // a [Cyborg] (play cost 5) to trash
        g.players[0].security = vec!["BT12-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "cost-6 > cost-5 → not a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the [Cyborg] hand card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤cost-5 opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-6 opp survives"
        );
    }

    // A [Cyborg] DIGI-EGG card: the trash cost takes "1 card" of ANY type, and a Digi-Egg card has
    // NO play cost at all. Ruling 57 (2): the cap "play cost ≤ the trashed card's play cost" then
    // has no value to compare against, so NO opponent Digimon qualifies — including one whose play
    // cost really is 0, which a `unwrap_or(0)` cap would have deleted.
    // PROVENANCE: Derived from official distinction between absence and numeric play cost; no
    // direct card-specific Q&A located.
    static CYBORG_EGG: CardDef = CardDef {
        number: "T-CYEGG",
        name: "Cyborgmon Egg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY // no play cost — Digi-Egg cards don't have one (Q843 / Q856)
    };
    static FOE0: CardDef = CardDef {
        number: "T-F0",
        name: "Zeromon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    /// REVERT-PROOF: restore `.then(|| (i, d.play_cost.unwrap_or(0)))` and drop the
    /// `if let Some(cap)` guard — the play-cost-0 opponent is deleted and this goes red.
    #[test]
    fn security_with_a_cost_less_trashed_card_deletes_nothing() {
        let reg = Registry::new(vec![&CARD, &BR, &CYBORG_EGG, &FOE0, &FOE5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BR"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-F0"])); // play cost 0
        g.players[1].battle.push(inst(11, &["T-F5"])); // play cost 5
        g.players[0].hand = vec!["T-CYEGG".into()]; // a [Cyborg] card with NO play cost
        g.players[0].security = vec!["BT12-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    panic!("no delete pick may be raised at all, got options {options:?}")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the cost is still paid — the Digi-Egg card WAS trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the play-cost-0 opponent survives: `no play cost` is not `play cost 0`"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "and so does the play-cost-5 one"
        );
    }
    #[test]
    fn security_cost_can_be_declined_even_with_a_payable_card() {
        let reg = Registry::new(vec![&CARD, &BR, &CYBORG5, &FOE5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[1].battle.push(inst(1, &[BR.number]));
        g.players[1].battle.push(inst(10, &[FOE5.number]));
        g.players[0].hand = vec![CYBORG5.number.into()];
        g.players[0].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, [CYBORG5.number]);
        assert_eq!(e.committed().players[0].trash, [CARD.number]);
        assert_eq!(e.committed().players[1].battle.len(), 2);
    }
}
