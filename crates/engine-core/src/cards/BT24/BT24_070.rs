//! BT24-070 Growlmon（グラウモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Dark Dragon].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] If you have 4 or fewer cards in your hand, you may play 1 purple
//!     Tamer card with a play cost of 4 or less from your trash without paying the cost.
//! [Inherited] [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 3 Digimon.
//! [Security] (none)
//! Q&A: none published for this card.
//!
//! - effect[0]/[1]: ONE body on TWO entries; the hand-size gate reads the LIVE hand at activation
//!   (the played/digivolved copy has already left the hand), then the gated free play
//!   (`common::play_one_card_from_zones_gated` over the trash).
//! - inherited `[When Attacking][OPT]`: a MANDATORY exact-Lv.3 opponent-Digimon delete (no "may").

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_070::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_070::PLAY_GATE;

/// "1 purple Tamer card with a play cost of 4 or less" — the trash play candidate.
fn purple_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Purple)
        && d.is_play_cost_at_most(4)
}

/// `[On Play]`/`[When Digivolving]`: hand ≤ 4 → gated free Tamer play from the trash.
fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you have 4 or fewer cards in your hand" — read live at activation.
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_tamer_le4, &PLAY_GATE)
}

/// Inherited `[When Attacking][Once Per Turn]`: delete 1 opponent level 3 Digimon (mandatory).
fn inherited_delete_lv3(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-070",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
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
                "[On Play] [When Digivolving] If you have 4 or fewer cards in your hand, you may play 1 purple Tamer card with a play cost of 4 or less from your trash without paying the cost.",
                "【登場時】【進化時】自分の手札が4枚以下なら、自分のトラッシュから、登場コスト4以下の紫のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】若我方手牌在4張卡片以下，從我方廢卡區中，1張登場消耗值4以下紫色的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】若我方持有的手牌不多于4张，则可以从我方的废弃区中，不支付费用登场1张登场费用不高于4的紫色驯兽师卡牌。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_delete_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PTAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "PurpleTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Costs 5 — NOT a candidate ("play cost of 4 or less").
    static PTAMER5: CardDef = CardDef {
        number: "T-PTAM5",
        name: "BigPurpleTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Purple Lv.3 digivolve target for the printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with hand ≤ 4: the ≤4-cost purple Tamer is played from the trash for free
    // (the 5-cost one is never offered).
    #[test]
    fn on_play_plays_purple_tamer_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &PTAMER, &PTAMER5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-070".into()];
        g.players[0].trash = vec!["T-PTAM".into(), "T-PTAM5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-PTAM".to_string()],
                        "only the ≤4-cost purple Tamer is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PTAM")),
            "the Tamer entered play"
        );
        assert_eq!(c.memory, 6 - 5, "only Growlmon's own play cost was paid");
    }

    // Hand > 4 at activation → the whole clause is silently skipped (no gate).
    #[test]
    fn on_play_hand_over_four_skips() {
        let reg = Registry::new(vec![&CARD, &PTAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        // 6 in hand → 5 left after playing Growlmon → still > 4.
        g.players[0].hand = vec![
            "BT24-070".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        g.players[0].trash = vec!["T-PTAM".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no decision — the hand gate fails"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PTAM"),
            "Tamer stayed in trash"
        );
    }

    // Inherited [When Attacking][OPT]: deletes an opponent Lv.3 (never the Lv.4).
    #[test]
    fn inherited_deletes_opponent_lv3() {
        let reg = Registry::new(vec![&CARD, &TOP5, &OPP3, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-070", "T-TOP5"]));
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        g.players[1].battle.push(inst(11, &["T-OPP4"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the Lv.3 is a legal target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 survives"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Growlmon with hand ≤ 4 plays the ≤4-cost purple Tamer from the trash for free.
    #[test]
    fn when_digivolving_plays_purple_tamer_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &HOST3, &PTAMER, &PTAMER5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["BT24-070".into()];
        g.players[0].trash = vec!["T-PTAM".into(), "T-PTAM5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-PTAM".to_string()],
                        "only the ≤4-cost purple Tamer is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PTAM")),
            "the Tamer entered play"
        );
    }
}
