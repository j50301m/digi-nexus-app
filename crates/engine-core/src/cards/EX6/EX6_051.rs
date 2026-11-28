//! EX6-051 NeoDevimon（ネオデビモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Fallen Angel].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] If your opponent has 5 or fewer cards in their hand, delete 1 of
//!     your opponent's level 4 or lower Digimon. If they have 7 or more cards, they trash 1 card in
//!     their hand.
//!   [On Deletion] If your opponent has 10 or more cards in their trash, you may play 1 [DanDevimon]
//!     from your trash without paying the cost.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Your opponent may trash 1 card in their hand. If they didn't
//!     trash, you may play 1 level 3 purple Digimon card from your trash without paying the cost.
//! [Security] (none)

use crate::card_query::catalog::ex6_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_051::DAN_PLAY_GATE;
use crate::decision::prompt::catalog::ex6_051::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_051::OPP_TRASH_FORCED;
use crate::decision::prompt::catalog::ex6_051::OPP_TRASH_MAY;

/// The named card [DanDevimon] (alias-aware).
fn is_dandevimon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn on_play_branch(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(1 - ctx.controller) <= 5
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, _| trash_if_seven(ctx),
        ));
    }
    trash_if_seven(ctx)
}

fn trash_if_seven(ctx: &Ctx) -> RunResult {
    let opponent = 1 - ctx.controller;
    if ctx.game.hand_len(opponent) < 7 {
        return Ok(Outcome::Nothing);
    }
    let indices = ctx.pick_zone_cards_for_prompt(
        opponent,
        opponent,
        CardZone::Hand,
        CardFilter::any(),
        1,
        1,
        &OPP_TRASH_FORCED,
    )?;
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opponent,
        indices,
    }]))
}

/// `[On Deletion]`: if the opponent has ≥10 cards in trash, you may play 1 [DanDevimon] from your
/// trash for free.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    let opp_trash = ctx.game.trash_len(opp);
    if opp_trash < 10 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_dandevimon, &DAN_PLAY_GATE)
}

/// Inherited `[When Attacking][Once Per Turn]`: the opponent MAY trash 1 hand card; if they didn't,
/// YOU may play 1 Lv.3 purple Digimon from your trash for free.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    opponent_may_trash_else_play_purple_lv3(ctx, &OPP_TRASH_MAY)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-051",
    name: "ネオデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
                "[On Play] [When Digivolving] If your opponent has 5 or fewer cards in their hand, delete 1 of your opponent's level 4 or lower Digimon. If they have 7 or more cards, they trash 1 card in their hand.",
                "【登場時】【進化時】相手の手札が5枚以下なら、Lv.4以下の相手のデジモン1体を消滅させる。相手の手札が7枚以上なら、相手は相手の手札を1枚破棄する。",
                "【登場時】【進化時】若對方手牌在5張以下，消滅對方1隻Lv.4以下的數碼寶貝。若對方手牌在7張以上，對方廢除對方手牌1張。",
                "【登场时】【进化时】若对方持有的手牌不多于5张，则消灭对方1只等级不高于Lv.4的数码宝贝。若对方持有7张或更多手牌，则对方丢弃其1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If your opponent has 10 or more cards in their trash, you may play 1 [DanDevimon] from your trash without paying the cost.",
                "【消滅時】相手のトラッシュが10枚以上なら、自分のトラッシュから、「ダンデビモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】若對方廢卡區的卡片10張以上，從我方廢卡區中，1張「但丁惡魔獸」不需耗費消耗值即可登場。",
                "【消灭时】若对方的废弃区中有10张或更多卡牌，则可以从我方的废弃区中，不支付费用登场1张“但丁恶魔兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Your opponent may trash 1 card in their hand. If they didn't trash, you may play 1 level 3 purple Digimon card from your trash without paying the cost.",
                "【アタック時】[ターンに1回]相手は相手の手札を1枚破棄できる。破棄しなかったなら、自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］對方可以廢除對方手牌1張。若沒有廢除，從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]对方可以丢弃其1张手牌。若没有丢弃，则可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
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
                run: |ctx| on_play_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_branch(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DANDEVIMON: CardDef = CardDef {
        number: "T-DAN",
        name: "ダンデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfive",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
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
    // A p0 [Main] Digimon that deletes iid 1 (a Cause::Effect deletion → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with opponent ≤5 hand: delete 1 opponent Lv.4-or-lower (Lv.5 not a target).
    #[test]
    fn on_play_le5_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-051".into()];
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 target
        g.players[1].battle.push(inst(11, &["T-O5"])); // Lv.5 not a target
        g.players[1].hand = vec!["T-O4".into(); 4]; // opponent ≤5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only opp Lv.4-"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.5 untouched"
        );
    }

    // A plain Purple Lv.4 digivolve source and the Purple Lv.5 / Lv.3 pair the inherited box needs.
    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static P5_TOP: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static P3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[1] `[When Digivolving]`: the same hand-size branch off the DIGIVOLVE entry (the test
    // above enters through the `[On Play]` box, effect[0]).
    #[test]
    fn when_digivolving_le5_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5, &P4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"])); // the Purple Lv.4 digivolve source
        g.players[0].hand = vec!["EX6-051".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 target
        g.players[1].battle.push(inst(11, &["T-O5"])); // Lv.5 not a target
        g.players[1].hand = vec!["T-O4".into(); 4]; // opponent ≤5 → the delete branch
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-P4".to_string(), "EX6-051".to_string()]),
            "NeoDevimon digivolved onto the Purple Lv.4"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.5 untouched"
        );
        assert_eq!(c.memory, 4, "the Purple Lv.4 digivolve line cost 3");
    }

    // effect[3] inherited `[When Attacking][Once Per Turn]`: the opponent DECLINES to trash, so the
    // "if they didn't trash" clause plays a Lv.3 purple out of your trash for free. No test reached
    // this box before — NeoDevimon has to be BURIED for an inherited box to be live.
    #[test]
    fn inherited_opponent_declines_you_play_from_trash() {
        let reg = Registry::new(vec![&CARD, &P5_TOP, &P3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-051", "T-P5"])); // NeoDevimon buried under a Lv.5 top
        g.players[0].trash = vec!["T-P3".into()]; // a Lv.3 purple in trash
        g.players[1].hand = vec!["T-FILL".into(); 2]; // the opponent HAS a hand but declines
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![]),  // the opponent's "you may trash 1" — declined
                Answer::Bool(true),       // your "play 1 level 3 purple from trash" gate
                Answer::Indices(vec![0]), // the Lv.3 purple in your trash
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "the opponent kept their whole hand (declined)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P3".to_string()]),
            "…so the Lv.3 purple was played from trash for free"
        );
        assert_eq!(c.memory, 3, "the trash play cost no memory");
    }

    // [On Deletion] with opponent ≥10 trash: play [DanDevimon] from own trash for free.
    #[test]
    fn on_deletion_plays_dandevimon_when_opp_trash_ge10() {
        let reg = Registry::new(vec![&CARD, &DANDEVIMON, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-051"])); // p0's NeoDevimon
        g.players[0].battle.push(inst(2, &["T-DEL"])); // deletes iid 1
        g.players[0].trash = vec!["T-DAN".into()]; // DanDevimon in own trash
        g.players[1].hand = vec!["T-FILL".into(); 6]; // exactly 6 → the [On Play] branch is dead; irrelevant here
        g.players[1].trash = vec!["T-FILL".into(); 10]; // opponent ≥10 trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DAN")),
            "DanDevimon was played from trash for free"
        );
    }

    // [On Deletion] with opponent <10 trash: no play offered.
    #[test]
    fn on_deletion_no_play_when_opp_trash_lt10() {
        let reg = Registry::new(vec![&CARD, &DANDEVIMON, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-051"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["T-DAN".into()];
        g.players[1].trash = vec!["T-FILL".into(); 9]; // <10
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no play prompt when opponent trash <10"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DAN")),
            "DanDevimon not played"
        );
    }
}
