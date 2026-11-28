//! BT23-013 Jesmon（ジエスモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Holy Warrior]/[Royal Knight]/[CS].
//! Digivolve: Red Lv.5: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] [SaviorHuckmon]/Lv.5 w/[CS] trait: Cost 3
//!   [Digivolve] While opponent has a 10000 DP or higher Digimon, [Huckmon]: Cost 5
//! [Effect]
//!   ＜Rush＞ ＜Alliance＞
//!   [When Digivolving] [When Attacking] You may play 1 [Atho, René & Por] Token or, from your hand
//!     or trash, 1 Digimon card with [Sistermon] in its name without paying the cost. This effect
//!     can't play cards with the same names as any of your Digimon. (Digimon/white/6000 DP/＜Reboot＞
//!     ＜Blocker＞ ＜Decoy (Red)/(Black)＞)
//!   [Your Turn] [Once Per Turn] When any of your other Digimon are played, this Digimon may attack.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5222 — the Digimon played mid-attack may then be suspended by ＜Alliance＞ etc.
//!   Q5223 — the [Your Turn] effect can activate mid-attack but a NEW attack declaration can't be
//!     made during an attack (the may-attack is a no-op then).

use crate::card_query::catalog::bt23_013 as query;
use crate::cards::prelude::*;

/// The [Atho, René & Por] Token's registry key (the BT20-017 token file, shared by BT23-013).
const ATHO_TOKEN: &str = "BT20-AthoReneAndPor";

use crate::decision::prompt::catalog::bt23_013::MODE_PROMPT;
use crate::decision::prompt::catalog::bt23_013::MODE_TOKEN;
use crate::decision::prompt::catalog::bt23_013::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_013::{PLAY_FROM_HAND, PLAY_FROM_TRASH};

/// N10 condition: "while opponent has a 10000 DP or higher Digimon" — walk the opponent's battle
/// area reading live `effective_dp` (evaluated at `digivolve_costs` time, never inside a
/// persistent's `apply`, so no `collect_modifiers` recursion).
fn opp_has_10000dp_digimon(pctx: &PersistentCtx) -> bool {
    (0..2)
        .filter(|p| *p != pctx.controller)
        .flat_map(|p| pctx.game.battle(p))
        .filter(|i| top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .any(|i| pctx.dp(&i.iid()) >= 10000)
}

/// `[When Digivolving] [When Attacking]`: you may play 1 [Atho, René & Por] Token OR 1
/// [Sistermon]-named Digimon card from your hand or trash for free — never a card sharing a name
/// with any of your Digimon.
fn play_token_or_sistermon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "any of your Digimon" — the board's same-name question against each face-up battle Digimon
    // (§2-3-1 / Q5224: alias-aware on both sides; a §15-12-2 rename folds in).
    let field: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .map(|i| i.iid())
        .collect();
    let blocked = |d: LiveCard<'_>| {
        field
            .iter()
            .any(|i| ctx.game.shares_name_with_card(ctx.registry, i, d))
    };
    let token_ok = ctx.registry.get(ATHO_TOKEN).is_some_and(|t| !blocked(t));
    // [Sistermon]-named Digimon cards in hand + trash, minus the same-name exclusions.
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    {
        for (zone, cards) in [
            (Zone::Hand, ctx.game.own_hand()),
            (Zone::Trash, ctx.game.trash(p)),
        ] {
            for (i, c) in cards.iter().enumerate() {
                let ok = ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_CONTAINS_1.matches(&d)
                        && !blocked(d)
                });
                if ok {
                    cands.push((zone, i, c.clone()));
                }
            }
        }
    }
    if !token_ok && cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let mut options: Vec<CardId> = cands.iter().map(|(_, _, card)| card.clone()).collect();
        let mut groups = Vec::new();
        let mut play_sources = Vec::new();
        for (zone, prompt) in [
            (Zone::Hand, &PLAY_FROM_HAND),
            (Zone::Trash, &PLAY_FROM_TRASH),
        ] {
            let eligible: Vec<_> = cands
                .iter()
                .enumerate()
                .filter_map(|(index, (from, _, _))| (*from == zone).then_some(index))
                .collect();
            if !eligible.is_empty() {
                play_sources.push((
                    groups.len(),
                    if zone == Zone::Hand {
                        CardZone::Hand
                    } else {
                        CardZone::Trash
                    },
                ));
                groups.push(PromptGroup::selection(prompt, eligible, (0, 1)));
            }
        }
        let token_index = options.len();
        if token_ok {
            options.push(ATHO_TOKEN.to_string());
            groups.push(PromptGroup::selection(
                &MODE_TOKEN,
                vec![token_index],
                (0, 1),
            ));
        }
        let combinations = (0..options.len()).map(|index| vec![index]).collect();
        let mut selection = ctx.pick_grouped_combinations_prompt(
            options,
            groups,
            Vec::new(),
            combinations,
            &MODE_PROMPT,
        );
        for (role, from) in play_sources {
            selection = ctx.for_play_role(p, from, role, selection);
        }
        let Some(&pos) = selection?.first() else {
            return Ok(Outcome::Nothing);
        };
        if token_ok && pos == token_index {
            return Ok(Outcome::Sequence(vec![Op::CreateToken {
                player: p,
                token: ATHO_TOKEN.to_string(),
                count: 1,
            }]));
        }
        let Some((zone, index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: *zone,
            index: *index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][Once Per Turn]` `When::WhenPlayed`: when one of your OTHER Digimon is played, this
/// Digimon may attack (declinable; a no-op while an attack is already in flight, Q5223).
fn on_other_digimon_played(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "any of your OTHER Digimon are played" — own side, NOT this Jesmon (BT20-017 idiom).
        if *player != ctx.controller || ctx.self_iid.clone() == Some(iid.clone()) {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q5223: a new attack declaration can't be made during an attack.
    if ctx.game.current_attack().is_some() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-013",
    name: "ジエスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[SaviorHuckmon]/Lv.5 w/[CS] trait: Cost 3" — an OR:
        // a bare-bracket exact-name line PLUS a colourless Lv.5 [CS]-trait line.
        DigivolveReq {
            cost: 3,
            name_exact: Some("セイバーハックモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("ハックモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 5,
        condition: opp_has_10000dp_digimon,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Rush, Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may play 1 [Atho, René & Por] Token or, from your hand or trash, 1 Digimon card with [Sistermon] in its name without paying the cost. This effect can't play cards with the same names as any of your Digimon. (Digimon/white/6000 DP/＜Reboot＞ ＜Blocker＞ ＜Decoy (Red)/(Black)＞)",
                "【進化時】【アタック時】「アト＆ルネ＆ポル」（デジモン・白・DP6000・≪再起動≫≪ブロッカー≫≪デコイ《赤》/《黒》≫）トークン1体か、自分の手札/トラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。この効果では、自分のデジモンと同じ名称のカードは登場できない。",
                "【進化時】【攻擊時】1隻「阿多＆勒內＆波爾」（數碼寶貝・白・DP6000・《再起動》《格擋》《誘餌《紅》/《黑》》）的指示物、或從我方手牌/廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。以此效果，和我方數碼寶貝相同名稱的卡片無法登場。",
                "【进化时】【攻击时】可以不支付费用登场1只“阿多&勒内&波尔”（数码宝贝·白色·DP6000·《重启》《阻挡者》《诱饵<红色>/<黑色>》）的替代卡，或可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。通过此效果，无法登场与我方数码宝贝相同名称的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your other Digimon are played, this Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場したとき、このデジモンでアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場時，可使用此數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场时，可以用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_token_or_sistermon(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_digimon_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt20_athoreneandpor::CARD as ATHO;

    static RED5: CardDef = CardDef {
        number: "T-RED5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP10K: CardDef = CardDef {
        number: "T-O10",
        name: "Opp10kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static SIS_NOIR: CardDef = CardDef {
        number: "T-SISN",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SIS_BLANC: CardDef = CardDef {
        number: "T-SISB",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FRIEND: CardDef = CardDef {
        number: "T-FRI",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // The conditional [Huckmon] line: with an opponent 10000 DP Digimon on the board, Jesmon
    // digivolves from a plain Huckmon for cost 5.
    #[test]
    fn huckmon_line_live_while_opponent_has_10000_dp() {
        let reg = Registry::new(vec![&CARD, &HUCK, &OPP10K, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HUCK"]));
        g.players[0].hand = vec!["BT23-013".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-O10"]));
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the token/Sistermon box
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT23-013")),
            "Jesmon digivolved from the Huckmon"
        );
        assert_eq!(c.memory, 0, "the conditional line costs 5 (5 − 5 = 0)");
    }

    // Without a 10000 DP opponent Digimon the [Huckmon] line is dead: the digivolve is refused.
    #[test]
    fn huckmon_line_dead_without_10000_dp() {
        let reg = Registry::new(vec![&CARD, &HUCK, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HUCK"]));
        g.players[0].hand = vec!["BT23-013".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-HUCK")),
            "the Huckmon is unchanged — no legal digivolve line"
        );
        assert_eq!(c.memory, 5, "no cost paid");
    }

    // [When Digivolving]: gate yes → mode pick (both halves available) → the token enters the field.
    #[test]
    fn when_digivolving_plays_token() {
        let reg = Registry::new(vec![&CARD, &RED5, &SIS_BLANC, &ATHO, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED5"]));
        g.players[0].hand = vec!["BT23-013".into()];
        g.players[0].trash = vec!["T-SISB".into()];
        g.players[0].deck = vec!["T-FILL".into()];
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
                DecisionKind::ChooseGrouped { options, .. } => {
                    let token = options.iter().position(|card| card == ATHO_TOKEN).unwrap();
                    e.answer_choice(Answer::Indices(vec![token]))
                }
                // The later ChooseMode is the [Your Turn] may-attack → 0 declines.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(ATHO_TOKEN)),
            "the [Atho, René & Por] Token entered the field"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SISB".to_string()),
            "the Sistermon stayed in trash"
        );
    }

    #[test]
    fn token_and_each_hand_or_trash_copy_are_one_optional_choice() {
        let reg = Registry::new(vec![&CARD, &RED5, &SIS_BLANC, &ATHO, &FILLER]);
        for chosen in [None, Some(0), Some(1), Some(2)] {
            let mut g = base();
            g.players[0].battle.push(inst(1, &["T-RED5"]));
            g.players[0].hand = vec!["BT23-013".into(), "T-SISB".into()];
            g.players[0].trash = vec!["T-SISB".into()];
            g.players[0].deck = vec!["T-FILL".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChooseGrouped {
                options,
                groups,
                zones,
                ..
            } = e.decision().unwrap().kind.selection_kind()
            else {
                panic!("one concrete token/hand/trash choice");
            };
            assert_eq!(options, &["T-SISB", "T-SISB", ATHO_TOKEN]);
            assert_eq!(groups.len(), 3);
            assert!(
                zones.is_empty(),
                "the token is a creation, not a fictitious card zone"
            );
            let before = serde_json::to_value(e.game()).unwrap();
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0, 1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                serde_json::to_value(e.game()).unwrap(),
                before,
                "exactly one alternative may execute"
            );
            e = Engine::restore(e.snapshot(), &reg);
            let mut result = e.answer_choice(
                chosen.map_or(Answer::Bool(false), |index| Answer::Indices(vec![index])),
            );
            for _ in 0..4 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                // A successful play triggers Jesmon's independent may-attack effect.
                result = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => {
                        panic!("unexpected follow-up after the concrete play choice: {other:?}")
                    }
                };
            }
            assert_eq!(result, StepResult::Idle);
            let board = &e.committed().players[0];
            assert_eq!(
                board.hand.iter().any(|card| card == "T-SISB"),
                chosen != Some(0)
            );
            assert_eq!(
                board.trash.iter().any(|card| card == "T-SISB"),
                chosen != Some(1)
            );
            assert_eq!(
                board
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|card| card == "T-SISB")),
                matches!(chosen, Some(0 | 1))
            );
            assert_eq!(
                board
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|card| card == ATHO_TOKEN)),
                chosen == Some(2)
            );
        }
    }

    // Same-name exclusion: with a fielded [Sistermon Noir] AND a fielded token, the hand Noir and
    // the token are both barred — only the trash [Sistermon Blanc] is playable.
    #[test]
    fn same_name_exclusion_filters_token_and_cards() {
        let reg = Registry::new(vec![&CARD, &RED5, &SIS_NOIR, &SIS_BLANC, &ATHO, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED5"]));
        g.players[0].battle.push(inst(2, &["T-SISN"]));
        g.players[0].battle.push(inst(3, &[ATHO_TOKEN]));
        g.players[0].hand = vec!["BT23-013".into(), "T-SISN".into()];
        g.players[0].trash = vec!["T-SISB".into()];
        g.players[0].deck = vec!["T-FILL".into()];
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
                // The concrete choice offers only Blanc; both same-named alternatives are barred.
                DecisionKind::ChooseGrouped { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-SISB".to_string()],
                        "only the Blanc is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SISB")),
            "the [Sistermon Blanc] was played from trash"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SISN".to_string()),
            "the same-named Noir stayed in hand"
        );
    }

    // [Your Turn][OPT]: when another of your Digimon is played, Jesmon may attack — accept and hit
    // the player (Jesmon suspends on declare, the security card is checked).
    #[test]
    fn other_played_jesmon_may_attack() {
        let reg = Registry::new(vec![&CARD, &FRIEND, &FILLER]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["BT23-013"]));
        g.players[0].hand = vec!["T-FRI".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The may-attack target pick: mode 0 declines, so pick the first real target.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "Jesmon attacked (suspended on declare)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked"
        );
    }
}
