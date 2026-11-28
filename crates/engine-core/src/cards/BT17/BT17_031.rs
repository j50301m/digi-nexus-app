//! BT17-031 Renamon（レナモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2
//!   / Rookie / Data / [Beastkin].
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Kyubimon],
//!   [Taomon] or [Sakuyamon] in its name, and 1 [Rika Nonaka] or 1 Option card with a cost of 2
//!   or more among them to the hand. Return the rest to the bottom of the deck.
//! Inherited: [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, 1
//!   of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.
//! Security: (none)
//! Q&A (shared with BT17-032/038): Q2778/Q2779 — the "when you use an Option" trigger activates
//!   after the used Option's [Main] resolves, and ONLY on an actual USE (a [Security]-effect / not-
//!   used activation doesn't count). Q2781/Q5453 — the "cost of 2 or more" reads the Option's
//!   ORIGINAL/printed use cost, so a card whose pay-cost is reduced to ≤1 still triggers.
//!
//! - effect[0] `[On Play]` reveal-3 two-group add: group A = a DIGIMON card with [Kyubimon],
//!   [Taomon] or [Sakuyamon] in its name; group B = a [Rika Nonaka] card (any type) OR an Option
//!   card with a (printed) cost ≥2. Each add is MANDATORY when a candidate exists ("Add 1 …", no
//!   "you may"); group B's pick excludes the offset group A already took (two DISTINCT cards). Rest
//!   → deck bottom (the owned reveal batch).

use crate::card_query::catalog::bt17_031 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_031::GROUP_NAMED_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_031::GROUP_RIKA_OR_OPTION;

use crate::decision::prompt::catalog::bt17_031::ADD_NAMED;
use crate::decision::prompt::catalog::bt17_031::ADD_RIKA_OR_OPTION;
use crate::decision::prompt::catalog::bt17_031::SECA_MINUS;

/// A DIGIMON card with [Kyubimon], [Taomon] or [Sakuyamon] in its name.
fn named_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_KYUBIMON)
            || d.matches_name(&query::NAME_CONTAINS_2)
            || d.matches_name(&query::NAME_CONTAINS_SAKUYAMON))
}

/// A [Rika Nonaka] card (any type), OR an Option card with a printed cost of 2 or more.
fn rika_or_option_cost2(ctx: &Ctx, d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_4)
        || (d.is_option_card()
            && ctx
                .option_use_cost(ctx.controller, CardZone::Deck, d)
                .matches(|cost| cost >= 2))
}

// [On Play]: reveal top 3, add 1 named Digimon + 1 [Rika]/cost≥2 Option, rest to deck bottom.
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A a named Digimon, group B a [Rika Nonaka] or cost≥2 Option —
            // each mandatory when a candidate exists; "two DISTINCT cards" is the window's unconditional
            // cross-role exclusion.
            let named_offsets = offsets_where(&named_digimon);
            let other_offsets = offsets_where(&|d| rika_or_option_cost2(ctx, d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_NAMED.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_NAMED_DIGIMON.clone()),
                            eligible: named_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_RIKA_OR_OPTION.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RIKA_OR_OPTION.clone()),
                            eligible: other_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): when YOU use an Option with a
/// printed cost ≥2, 1 opponent Digimon gains ＜Security A. -1＞ until the end of their turn.
/// Shared verbatim with BT17-032.
pub fn inherited_option_used_seca(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "when YOU use"
    }
    // Q2781/Q5453: read the used card's ORIGINAL/printed use cost, not the reduced pay amount.
    if !facts.use_cost().at_least(2) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECA_MINUS)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-031",
    name: "レナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Kyubimon], [Taomon] or [Sakuyamon] in its name, and 1 [Rika Nonaka] or 1 Option card with a cost of 2 or more among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「キュウビモン」/「タオモン」/「サクヤモン」を含むデジモンカードと「牧野留姫」か使用コスト2以上のオプションカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝卡和「牧野留姬」或消耗值2以上的行動卡各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝卡牌和1张“牧野留姫”或费用为2或更高的选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_seca(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KYUBI: CardDef = CardDef {
        number: "T-KYU",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A cost-1 Option ([Main] draws 1) — under the ≥2 threshold; must NOT trigger the inherited box.
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Smallopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A cost-2 Option ([Main] draws 1) — the inherited-box trigger source.
    static OPT2_ACTIVE: CardDef = CardDef {
        number: "T-OPT2A",
        name: "Bigactopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal Kyubimon + Rika + Plain → add the Kyubimon and the Rika; Plain to bottom.
    #[test]
    fn on_play_adds_named_and_rika() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &RIKA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT17-031".into()];
        // deck top = last element; offsets 0/1/2 = KYUBI/RIKA/PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-RIKA".into(), "T-KYU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // For the merged window, take each role's first eligible in order (greedy).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-KYU"),
            "added the named Digimon"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RIKA"),
            "added Rika"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-PLN"),
            "Plain returned to deck"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PLN"));
    }

    // [On Play]: a cost-2 Option qualifies for group B (no [Rika] present).
    #[test]
    fn on_play_option_cost2_qualifies_group_b() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPT2, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT17-031".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-OPT2".into(), "T-KYU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPT2"),
            "cost-2 Option added"
        );
    }

    // inherited [Your Turn][OPT]: using a cost-2 Option grants 1 opp Digimon ＜Security A. -1＞.
    #[test]
    fn inherited_seca_minus_on_cost2_option() {
        // &KYUBI must be registered — it's the buried Renamon's Yellow host (top card), which both
        // keeps the inherited box buried/live AND meets the Yellow Option's §4-22 colour requirement.
        let reg = Registry::new(vec![&CARD, &OPT2_ACTIVE, &OPP, &KYUBI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // Renamon buried under a Digimon (top) so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT17-031", "T-KYU"]));
        g.players[0].hand = vec!["T-OPT2A".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp Digimon gained ＜Security A. -1＞"
        );
    }

    // inherited box does NOT fire for a cost-1 Option (below the ≥2 threshold).
    #[test]
    fn inherited_no_fire_below_cost2() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPT1, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-031", "T-KYU"]));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "no ＜Security A. -1＞ for a cost-1 Option"
        );
    }
}
