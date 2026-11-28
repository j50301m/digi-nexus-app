//! EX8-056 Syakomon（シャコモン） — Digimon / Purple / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Crustacean]/[DS].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DS] trait: Cost 0.
//! [Effect]
//!   [On Deletion] ＜Draw 1＞ and trash 1 card in your hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.
//! [Security] (none)
//!
//! - digivolve: printed Purple Lv.2 cost 0 line PLUS the [Special Digivolution Condition] trait line
//!   "Lv.2 w/[DS] trait: Cost 0" (no colour gate — a trait-scoped `DigivolveReq{ traits: &["DS"] }`,
//!   EX8-017 idiom). The two lines are parallel; the engine dedups equal cost.
//! - effect[0] `[On Deletion]`: "＜Draw 1＞ and trash 1 card in your hand" — the shared
//!   `common::draw_one_then_trash_one` body (it carries its own prompt). Draw is FORCED; the trash
//!   picks from the hand the draw produced, so the drawn card is trashable. MANDATORY (no "may").
//! - inherited `[When Attacking][Once Per Turn]`: delete 1 opponent level-3 Digimon
//!   (`Filter::opponent_digimon().min_level(3).max_level(3)`, `Op::Delete`). Mandatory labeled pick;
//!   no level-3 opponent ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_056::DELETE_L3;

/// Inherited `[When Attacking][Once Per Turn]`: delete 1 of the opponent's level-3 Digimon.
fn inherited_delete_level3(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    Ok(match ctx.pick_digimon_prompt(filter, false, &DELETE_L3)? {
        Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX8-056",
    name: "シャコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[DS] trait: Cost 0 (trait-scoped, no colour gate).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CRUSTACEAN, crate::TypeTrait::DS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.",
                "【アタック時】[ターンに1回]Lv.3の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.3的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Draw 1＞ and trash 1 card in your hand.",
                "【消滅時】≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【消滅時】《1抽》、廢除我方手牌1張。",
                "【消灭时】《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| crate::cards::common::draw_one_then_trash_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_delete_level3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.2 [DS] — satisfies ONLY the trait special line (not the purple colour line).
    static DS2: CardDef = CardDef {
        number: "T-DS2",
        name: "Dsbabymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Syakomon's INHERITED [When Attacking] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A level-3 opponent (the inherited delete target).
    static FOE3: CardDef = CardDef {
        number: "T-FOE3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A level-4 opponent (NOT a legal delete target).
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [Special Digivolution Condition] trait line: a YELLOW Lv.2 [DS] digivolves in for cost 0.
    #[test]
    fn digivolves_via_ds_trait_line_for_zero() {
        let reg = Registry::new(vec![&CARD, &DS2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-DS2"])];
        g.players[0].hand = vec!["EX8-056".into()];
        g.players[0].deck = vec!["T-DS2".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 20);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-DS2", "EX8-056"]);
        assert_eq!(c.memory, 5, "the trait line costs 0");
    }

    // [On Deletion]: draw 1 and trash 1 from hand (mandatory) when Syakomon is deleted.
    #[test]
    fn on_deletion_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &FOE4, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn: p1 attacks p0's suspended Syakomon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // keep it p1's turn
        g.next_iid = 40;
        // p0 Syakomon (1000, suspended → attackable), no top so it's the top card itself.
        g.players[0].battle.push(inst(1, &["EX8-056"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].hand = vec!["T-FILL".into()]; // 1 hand card to trash
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // draw source
        // p1 attacker strong enough to delete the 1000 Syakomon.
        g.players[1].battle.push(inst(10, &["T-FOE4"]));
        let hand_before = g.players[0].hand.len();
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Syakomon deleted in battle"
        );
        // Net: +1 draw then -1 trash ⇒ hand size unchanged; deck lost the drawn card.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "drew 1, trashed 1 → hand size unchanged"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "the draw took 1 from the deck"
        );
    }

    // Inherited [When Attacking]: delete 1 opponent level-3 Digimon (a level-4 is NOT a target).
    #[test]
    fn inherited_when_attacking_deletes_level3_only() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE3, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 40;
        g.players[0].battle = vec![inst(1, &["EX8-056", "T-TOP"])]; // Syakomon under a Lv.4 top
        g.players[1].battle = vec![inst(10, &["T-FOE3"]), inst(11, &["T-FOE4"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 opponent is deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 opponent survives"
        );
    }
}
