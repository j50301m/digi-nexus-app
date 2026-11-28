//! BT7-092 Flame Memory Boost!（フレイム・メモリーブースト！！） — Red Option, play cost 3.
//! Effect: [Main] 1 of your Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1
//!         additional security card.) Then, place this card in your battle area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't
//!         activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! A8 ＜Delay＞ (the ST12-15 shape). Whole-card ownership: three boxes.
//!
//! References: §16-17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_092::GRANT_PICK;

/// On-use `[Main]`: grant ＜Security Attack +1＞ to a chosen your-Digimon (skip if none), then place
/// this Option in the battle area.
fn main_grant_then_place(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your Digimon gains …" carries no "may": §15-1-5 mandatory, so the pick is forced.
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? {
        ops.push(Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

use crate::decision::prompt::catalog::bt7_092::DELAY_GATE;

/// In-battle ＜Delay＞ payload: trash this Option (the activation cost), then gain 2 memory.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-092",
    name: "フレイム・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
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
                "[Main] 1 of your Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.) Then, place this card in your battle area.",
                "【メイン】このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。その後、このカードをバトルエリアに置く。",
                "【主要】此回合內，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。之後，將此卡片放置在戰鬥區。",
                "【主要】本回合中，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.) ・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリーを+2する。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】《延迟》（可从战斗区中丢弃此卡牌并发动以下效果。此效果无法在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): grant ＜Security Attack +1＞ + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_then_place(ctx),
        }),
        // In-battle ＜Delay＞ [Main] (Top): trash this + gain 2 memory.
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        // [Security]: place this card in its owner's battle area.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Using it: a chosen Digimon gains ＜Security Attack +1＞ for the turn, and the Option lands in the
    // battle area (locked this turn).
    #[test]
    fn use_grants_security_attack_and_places_option() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100; // the placed Option gets a fresh iid (≠ the manual iid 1)
        g.players[0].battle.push(stack_of(1, &["T-RED"])); // a red Digimon (also the colour req)
        g.players[0].hand = vec!["BT7-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the chosen Digimon gained ＜Security Attack +1＞"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT7-092"))
            .expect("the Option should be in the battle area");
        assert!(opt.played_this_turn, "§16-17 same-turn lockout flag");
        // ＜Delay＞ can't be activated the turn it entered play.
        let opt_iid = opt.iid;
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt_iid })
        );
    }

    // ＜Delay＞ activation (from a prior turn): trash the Option, gain 2 memory.
    #[test]
    fn delay_activation_gains_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        // The Option already sits in the battle area from a PRIOR turn (lockout cleared).
        let mut opt = stack_of(1, &["BT7-092"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT7-092"));
        assert_eq!(crate::memory_from(c, 0), mem_before + 2, "gained 2 memory");
    }

    // [Security]: the revealed Option lands in its owner's battle area (not trashed).
    #[test]
    fn security_places_the_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        g.players[1].security = vec!["BT7-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-092")),
            "the Option was placed in p1's battle area"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT7-092"),
            "placed, not trashed"
        );
    }

    // "1 of your Digimon gains ＜Security Attack +1＞" carries no "may" (§15-1-5): the window is
    // forced, so answering with nothing must re-ask instead of resolving.
    #[test]
    fn the_grant_window_is_forced_not_optional() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-RED"]));
        g.players[0].battle.push(stack_of(2, &["T-RED"]));
        g.players[0].hand = vec!["BT7-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut window = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    window = Some((min, max));
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![])),
                        StepResult::AwaitDecision,
                        "refusing the mandatory grant must re-ask, not resolve"
                    );
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(window, Some((1, 1)), "min 1: the grant can't be declined");
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        // The Option already sits in the battle area from a PRIOR turn (lockout cleared).
        let mut opt = stack_of(1, &["BT7-092"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT7-092"));
        assert_eq!(crate::memory_from(c, 0), 1, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
