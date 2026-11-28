//! EX3-031 Veedramon（ブイドラモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, [Mythical Dragon], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [When Digivolving] Reveal the top 4 cards of your deck. Add 1 yellow card with [Dramon] in
//!         its name and 1 card with [Four Great Dragons] in its traits among them to your hand. Place
//!         the rest at the bottom of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its
//!         traits, 1 of those Digimon gains ＜Rush＞ for the turn.
//! Security: (none)
//! Q&A:
//!   Q3408/Q3409 — the reveal-add adds as many as possible (both groups if present, either alone
//!     otherwise): group A = yellow card with [Dramon] IN ITS NAME, group B = [Four Great Dragons].

use crate::card_query::catalog::ex3_031 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex3_031::RUSH_PICK;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_031::GROUP_YELLOW_DRAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_031::GROUP_FOUR_GREAT_DRAGONS;

use crate::decision::prompt::catalog::ex3_031::ADD_DRAMON_PROMPT;
use crate::decision::prompt::catalog::ex3_031::ADD_FGD_PROMPT;
use crate::decision::prompt::catalog::ex3_031::ADD_ONE_PROMPT;

/// Group A: "1 yellow card with [Dramon] in its name".
fn yellow_dramon_name(d: &impl CardFacts) -> bool {
    d.printed_colors().contains(&Color::Yellow) && d.matches_name(&query::NAME_CONTAINS_1)
}

/// Group B: "1 card with [Four Great Dragons] in its traits".
fn four_great_dragons(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_031::PRINTED_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let a: Vec<DeckOffset> = revealed_offsets_where(&reveal, yellow_dramon_name);
            let b: Vec<DeckOffset> = revealed_offsets_where(&reveal, four_great_dragons);
            let to_hand_offsets = pick_two_slot(ctx, &reveal, &a, &b)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Choose the offsets to add for "add 1 [A] and 1 [B]" where the categories may OVERLAP. Two
/// capacity-1 slots: the number added = the bipartite max matching (0/1/2 — a single card fills at
/// most one slot, Q3409). For 2, the slot-A pick is restricted to cards that keep slot B fillable so
/// the mandatory maximum is preserved, then slot B is picked excluding the slot-A card.
fn pick_two_slot(
    ctx: &Ctx,
    reveal: &[RevealedCard],
    a: &[DeckOffset],
    b: &[DeckOffset],
) -> Result<Vec<DeckOffset>, NeedDecision> {
    let mut union: Vec<DeckOffset> = a.to_vec();
    for &i in b {
        if !union.contains(&i) {
            union.push(i);
        }
    }
    let m = if union.is_empty() {
        0
    } else if a.is_empty() || b.is_empty() || union.len() == 1 {
        1
    } else {
        2
    };
    match m {
        0 => Ok(Vec::new()),
        1 => pick_cards_from_revealed_where(
            ctx,
            reveal,
            |r| union.contains(&r.offset),
            1,
            1,
            &ADD_ONE_PROMPT,
        ),
        _ => {
            // Slot A ([Dramon]): only cards that leave some other card for slot B ([FGD]) — the
            // joint-satisfiability pre-filter, KEPT under the merged window. The
            // window's own validation caps a DRAINED later role at empty, which would let slot A
            // legally starve slot B of its only card; Q3409's "add as many as possible" forces
            // the 2-add maximum, so slot A must not take the card slot B needs. In this m == 2
            // branch the shared helper's semantics are identical (both sets non-empty, filtered
            // result never empty).
            let a_cands = joint_first_role_cands(a, b);
            let sets = ctx.pick_roles_from_revealed_prompt(
                reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_DRAMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_DRAMON.clone()),
                            eligible: a_cands,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_FGD_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_FOUR_GREAT_DRAGONS.clone()),
                            eligible: b.to_vec(),
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut out: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            out.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(out)
        }
    }
}

/// inherited `[Your Turn][Once Per Turn]` (`When::WhenPlayed` board observer): when the controller
/// plays a Digimon with [Four Great Dragons] in its traits, that Digimon gains ＜Rush＞ for the turn.
fn on_fgd_played_grant_rush_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if ctx.game.turn() != ctx.controller || player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| four_great_dragons(&d)) {
            return false;
        }
        true
    })
}

fn on_fgd_played_grant_rush(ctx: &Ctx) -> RunResult {
    let subjects = ctx
        .event
        .digimon_plays()
        .filter(|play| {
            play.player == ctx.controller
                && play
                    .facts
                    .as_ref()
                    .is_some_and(|facts| facts.matches_trait(&query::PRINTED_1))
        })
        .map(|play| play.iid.clone())
        .collect();
    let Some(iid) = pick_one_surviving_member(ctx, subjects, &RUSH_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-031",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Reveal the top 4 cards of your deck. Add 1 yellow card with [Dramon] in its name and 1 card with [Four Great Dragons] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【進化時】自分のデッキの上から4枚オープンする。その中の名称に「ドラモン」を含む黄のカードと特徴に「四大竜」を持つカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【進化時】從我方卡組最上面翻開4張卡片。將其中名稱包含「龍獸」黃色的卡片和擁有「四大龍」特徵的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【进化时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“龙兽”的黄色卡牌和1张拥有“四大龙”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits, 1 of those Digimon gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)",
                "【自分のターン】［ターンに1回］特徴に「四大竜」を持つ自分のデジモンが登場したとき、このターンの間、そのデジモン1体は≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
                "【我方回合】［每回合1次］我方擁有「四大龍」特徵的數碼寶貝登場時，在這個回合，該數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
                "【我方的回合】[每回合1次]当我方拥有“四大龙”特征的数码宝贝登场时，本回合中，其中1只数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_fgd_played_grant_rush_trigger)),
                run: |ctx| on_fgd_played_grant_rush(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Vmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow [Dramon]-name card that is NOT [Four Great Dragons] (group A only).
    static YDRAMON: CardDef = CardDef {
        number: "T-YD",
        name: "エアロブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A yellow [Dramon]-name card that IS also [Four Great Dragons] — matches BOTH groups.
    static FGD_BOTH: CardDef = CardDef {
        number: "T-FGD",
        name: "ホーリードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: an A-only card (AeroVeedramon) AND an overlap card (Magnadramon, both A & B)
    // are revealed → BOTH are added (the A-only fills slot A, the overlap fills slot B). This is the
    // overlap case `pick_grouped` would wrongly cap at 1. LOAD-BEARING ordering: the overlap card is
    // ON TOP (first in slot A's unfiltered eligible list), so the greedy answer takes it for slot A
    // and starves slot B unless the joint-satisfiability pre-filter removes it from slot A.
    #[test]
    fn overlap_adds_both_distinct_cards() {
        let reg = Registry::new(vec![&CARD, &SRC, &YDRAMON, &FGD_BOTH, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX3-031".into()];
        // After the §8-1-3 digivolve draw pops the tail, the top 4 are (top→) T-FGD, T-YD, fill, fill.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-YD".into(),
            "T-FGD".into(),
            "T-FILL".into(),
        ];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: slot A's PRE-FILTERED role can only take the A-only card (the
                // overlap card, though first in reveal order, is reserved for slot B).
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YD".to_string()),
            "the A-only card was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "the overlap card was ALSO added"
        );
    }

    // [When Digivolving]: ONLY an overlap card (Magnadramon) is revealed → add just 1 (one physical
    // card can fill only one slot — Q3409's "as many as possible" = 1 here).
    #[test]
    fn only_overlap_card_adds_one() {
        let reg = Registry::new(vec![&CARD, &SRC, &FGD_BOTH, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX3-031".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FGD".into(),
            "T-FILL".into(),
        ];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // hand = the §8-1-3 digivolve draw (a T-FILL) + the single reveal-add. The overlap card
        // fills only ONE slot (Q3409), so it is added EXACTLY once — a wrong double-add would put
        // two T-FGD in hand.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FGD").count(),
            1,
            "only 1 card added by the reveal (a single card fills one slot)"
        );
    }

    // Inherited [Your Turn]: buried Veedramon → playing a FGD Digimon grants it ＜Rush＞.
    #[test]
    fn inherited_grants_rush_to_played_fgd() {
        let reg = Registry::new(vec![&CARD, &FGD_BOTH, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-031", "T-FILL"]));
        g.players[0].hand = vec!["T-FGD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-FGD"))
            .expect("FGD played");
        assert!(
            crate::has_keyword(c, &reg, played.iid, Property::Rush),
            "played FGD gained ＜Rush＞"
        );
    }
}
