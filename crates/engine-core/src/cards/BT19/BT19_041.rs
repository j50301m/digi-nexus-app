//! BT19-041 Dynasmon（デュナスモン） — Digimon / Yellow·Red / Lv.6 / DP 11000 / play 11 / Mega / Data /
//!   [Holy Warrior]·[Royal Knight].
//! Digivolve: Yellow Lv.5: Cost 3 / Red Lv.5: Cost 3 (the two single-colour OR lines of the printed
//!   "Yellow/Red" cost-area requirement, §4-24 — NEVER one `&[Yellow,Red]` AND line).
//! [Effect]
//!   [On Play] [When Digivolving] By trashing your top security card, 1 of your Digimon gains ＜Blocker＞
//!     and gets +6000 DP until the end of your opponent's turn.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, if you have 2 or fewer
//!     security cards, ＜Recovery +1 ≪Deck≫＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3095 — when this would leave by an opponent's effect, you may FIRST activate this [All Turns]
//!   ＜Recovery＞ box (a non-preventing leave trigger), then a buried card's leave reactor (e.g.
//!   BT19-029 Tapirmon) — the leave still happens.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_041::COST_GATE;
use crate::decision::prompt::catalog::bt19_041::TARGET_PICK;

/// `[On Play]`/`[When Digivolving]`: by trashing your top security card, 1 of your Digimon gains
/// ＜Blocker＞ + 6000 DP until the end of your opponent's turn.
const TRASH_SEC_GRANT_BLOCKER_DP_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;
        let sec_len = ctx.game.security_len(p);
        if sec_len == 0 {
            return false; // can't pay / declined the optional "By" cost
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let dur = until_their_turn_end(ctx);

            // §15-7-2: the recipient is chosen only once the cost was actually paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Blocker,
                    duration: dur.clone(),
                },
                Op::ModifyDp {
                    iid: target,
                    delta: 6000,
                    duration: dur,
                },
            ]))
        }),
    }),
};

/// `[All Turns][Once Per Turn]` (`When::WouldLeaveSelf`): if you have ≤2 security cards,
/// ＜Recovery +1 ≪Deck≫＞. Non-preventing — the leave proceeds regardless.
fn would_leave_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec_len = ctx.game.security_len(p);
    if sec_len > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-041",
    name: "デュナスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top security card, 1 of your Digimon gains ＜Blocker＞ and gets +6000 DP until the end of your opponent's turn.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄することで、相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得て、DP+6000。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片，在對方回合結束前，我方1隻數碼寶貝獲得《格擋》、DP值+6000。",
                "【登场时】【进化时】可丢弃我方安防区最上方的1张卡牌，直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果，且DP+6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, if you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、自分のセキュリティが2枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，若我方安全區卡片在2張以下，《復活+1《卡組》》。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，若我方持有的安防卡牌不多于2张，则《恢复+1〈卡组〉》。",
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
                stages: &TRASH_SEC_GRANT_BLOCKER_DP_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_SEC_GRANT_BLOCKER_DP_STAGES,
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Option whose [Main] deletes iid 1 (drives the WouldLeaveSelf ＜Recovery＞).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_are_single_colour() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
    }

    // [When Digivolving]: trash top security → 1 of your Digimon gains ＜Blocker＞ and +6000 DP.
    #[test]
    fn when_digivolving_grants_blocker_and_dp() {
        let reg = Registry::new(vec![&CARD, &YELLOW5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"])); // the source / beneficiary
        g.players[0].hand = vec!["BT19-041".into()];
        g.players[0].deck = vec!["T-Y5".into(), "T-Y5".into()]; // §8-1-3 draw
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security was trashed"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the Digimon gained ＜Blocker＞"
        );
        // After digivolving, iid 1's top is Dynasmon (printed DP 11000) — the +6000 grant stacks on it.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000 + 6000,
            "+6000 DP applied"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_grants_blocker_and_dp() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-041".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security was trashed"
        );
        let dyna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT19-041"))
            .expect("Dynasmon on the field");
        assert!(
            crate::has_keyword(c, &reg, dyna.iid, Property::Blocker),
            "the Digimon gained ＜Blocker＞ via [On Play]"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, dyna.iid),
            11000 + 6000,
            "+6000 DP applied"
        );
    }

    // [All Turns][OPT] WouldLeaveSelf: deleted with ≤2 security → ＜Recovery +1＞.
    #[test]
    fn would_leave_recovery_when_low_security() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — their effect deletes p0's Dynasmon (a leave)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-041"])); // the deletion target
        g.players[0].deck = vec!["T-FILL".into()]; // the ＜Recovery＞ card
        g.players[0].security = vec![SecCard::down("T-FILL".into())]; // 1 ≤ 2 → recovery
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Dynasmon still left (non-preventing)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ added a security card (1 → 2)"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the recovery card came off the deck top"
        );
    }

    // WouldLeaveSelf with >2 security → no ＜Recovery＞.
    #[test]
    fn no_recovery_above_two_security() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-041"]));
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3]; // 3 > 2 → no recovery
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "no recovery while >2 security"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "deck top stayed"
        );
    }
}
