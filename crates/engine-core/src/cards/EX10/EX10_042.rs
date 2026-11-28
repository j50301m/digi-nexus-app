//! EX10-042 GulusGammamon（グルスガンマモン） — Digimon / Purple·Red / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Dragonkin].
//! Digivolve: Purple·Red Lv.3: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Gammamon]: Cost 2
//!   [On Play] [When Digivolving] Trash the top 2 cards of your deck. Then, you may place 1 Digimon
//!     card with [Gammamon] in its name from your trash as this Digimon's bottom digivolution card.
//!   [Your Turn] [Once Per Turn] When effects add to this Digimon's digivolution cards, this Digimon
//!     may digivolve into [Regulusmon] in the hand or trash with the digivolution cost reduced by 1.
//! [Inherited]
//!   ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's
//!     unsuspended Digimon with the highest DP.)
//! [Security] (none)
//!
//! Q&A references: Q2965, Q749.

use crate::card_query::catalog::ex10_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_042::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex10_042::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex10_042::PLACE_PICK;

fn is_gammamon(ctx: &Ctx, c: &CardId) -> bool {
    ctx.registry.get(c).is_some_and(|d| {
        d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GAMMAMON.matches(&d)
    })
}

// "[Regulusmon]" is a bare-bracket name reference = the specific named card (alias-aware `name_is`,
// §2-3-1-2), NOT a "in its name" contains match.
fn is_regulusmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
}

/// `[On Play][When Digivolving]`: mill your deck 2, then may place a [Gammamon]-name Digimon card
/// from the trash that mill produced as this Digimon's bottom dv card.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        }],
        move |ctx, _applied| {
            let p = ctx.controller;
            // [Gammamon]-name Digimon cards in the trash (index + card).
            let gamma: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| is_gammamon(ctx, c))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if gamma.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = gamma.iter().map(|(_, c)| c.clone()).collect();
            let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some((idx, _)) = gamma.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: p,
                host: me,
                indices: vec![*idx],
                below_top: false, // "bottom digivolution card"
            }]))
        },
    ))
}

#[derive(Clone)]
enum IntoSrc {
    Hand(usize),
    Trash(usize),
}

/// The hand + trash [Regulusmon] cards `me` could digivolve into, on each zone's own axes.
fn regulusmon_sources(ctx: &Ctx, me: Iid) -> Vec<(IntoSrc, CardId)> {
    let mut out: Vec<(IntoSrc, CardId)> = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex10_042::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| is_regulusmon(d),
    ) {
        if let Some(c) = ctx.game.own_hand().get(i).cloned() {
            out.push((IntoSrc::Hand(i), c));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex10_042::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| is_regulusmon(d),
    ) {
        if let Some(c) = ctx.game.trash(ctx.controller).get(i).cloned() {
            out.push((IntoSrc::Trash(i), c));
        }
    }
    out
}

/// `[Your Turn][OPT]`: when effects add to this Digimon's dv cards, optionally digivolve into
/// [Regulusmon] in the hand or trash with the cost reduced by 1.
fn on_dvc_added(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { host, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me {
        return Ok(Outcome::Nothing); // "THIS Digimon's digivolution cards"
    }
    let sources = regulusmon_sources(ctx, me.clone());
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = sources.iter().map(|(_, c)| c.clone()).collect();
        let zones: Vec<CardZone> = sources
            .iter()
            .map(|(s, _)| match s {
                IntoSrc::Hand(_) => CardZone::Hand,
                IntoSrc::Trash(_) => CardZone::Trash,
            })
            .collect();
        let Some((src, _)) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 1, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&j| sources.get(j).cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        let ops = match src {
            // §2-3-5-2: the −1 belongs to THIS digivolution's cost, so it rides the operation and
            // cannot leak to a later digivolution when this one is barred.
            IntoSrc::Hand(j) => vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me,
                hand_index: j,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::ex10_042::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            IntoSrc::Trash(k) => vec![Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: me,
                trash_index: k,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::ex10_042::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
        };
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-042",
    name: "グルスガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Purple·Red Lv.3 line: purple OR red (Q2965,).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gammamon]: Cost 2 — a bare-bracket name
        // reference = exact name (`name_exact`, §2-3-1-2; the Belphemon EX10-021 precedent).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[On Play] [When Digivolving] Trash the top 2 cards of your deck. Then, you may place 1 Digimon card with [Gammamon] in its name from your trash as this Digimon's bottom digivolution card.",
                "【登場時】【進化時】自分のデッキの上から2枚破棄する。その後、自分のトラッシュから、名称に「ガンマモン」を含むデジモンカード1枚をこのデジモンの進化元の下に置ける。",
                "【登場時】【進化時】從我方卡組最上面廢除2張卡片。之後，從我方廢卡區中，可將1張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面。",
                "【登场时】【进化时】丢弃我方卡组最上方的2张卡牌。此后，可以从我方的废弃区中，将1张名称中包含“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When effects add to this Digimon's digivolution cards, this Digimon may digivolve into [Regulusmon] in the hand or trash with the digivolution cost reduced by 1.",
                "【自分のターン】[ターンに1回]このデジモンの進化元が効果で増えたとき、このデジモンを手札/トラッシュの「レグルスモン」に支払う進化コスト-1で進化できる。",
                "【我方回合】［每回合1次］此數碼寶貝的進化元因效果而增加時，此數碼寶貝可以耗費進化消耗值-1進化成手牌/廢卡區中的「軒轅十四獸」。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，可以将此数码宝贝以需支付的进化费用-1进化成手牌/废弃区中的“轩辕十四兽”。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_dvc_added(ctx),
            },
        ),
    ],
    // Inherited ＜Raid＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Gammamon]-name Digimon card (trash source for the [On Play] place).
    static GAMMAMON: CardDef = CardDef {
        number: "T-GAMMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Regulusmon] whose printed line accepts a Lv.4 GulusGammamon (Lv.4 → Lv.5, cost 4).
    static REGULUSMON: CardDef = CardDef {
        number: "T-REG",
        name: "レグルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A printed Purple·Red Lv.3 digivolve source (satisfies either the purple or the red line).
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain filler Digimon (a placement material, not itself relevant to any filter).
    static FILLER: CardDef = CardDef {
        number: "T-FILLER",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` places its own controller's hand card under host iid 1 (
    // helper idiom, mirroring EX10-059's `OPP_STACK_ADDER`) — synthesizes `Event::UnderPlaced` on
    // GulusGammamon directly, without needing to replay the mill-and-place box first.
    static STACKER: CardDef = CardDef {
        number: "T-STACK",
        name: "Stackermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(1),
                            hand_index: 0,
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 4);
        // Printed Purple/Red Lv.3 cost-3 line — a colour list in ONE slot is an OR (Q2965,
        // ), so two single-colour lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3),
            "printed Purple Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3),
            "printed Red Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガンマモン") && r.cost == 2),
            "SDC [Gammamon] cost-2 line"
        );
        assert!(CARD.effects.iter().any(|e| e.when == When::WhenUnderPlaced));
        assert!(
            CARD.persistent
                .iter()
                .any(|p| p.active_at == ActiveAt::Inherited),
            "inherited ＜Raid＞"
        );
    }

    // Inherited ＜Raid＞: live while GulusGammamon is a digivolution card under an attacker.
    #[test]
    fn inherited_grants_raid() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-042", "T-OPP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Raid));
    }

    // [On Play] engine-driven: mill 2, then place the [Gammamon] card from the (post-mill) trash as
    // the bottom dv card.
    #[test]
    fn on_play_engine_mills_and_places_gammamon() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &PLAIN]);
        let mut g = base();
        g.memory = 10; // above the play cost (5)
        g.players[0].hand = vec!["EX10-042".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        g.players[0].trash = vec!["T-GAMMA".into()]; // a [Gammamon] source already in trash (index 0)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // place gate
                Answer::Indices(vec![0]), // the [Gammamon] trash card
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "milled 2 of the 3 deck cards");
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLN".to_string(), "T-PLN".to_string()],
            "the [Gammamon] card left the trash (placed); the 2 milled plains stayed"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-042"))
            .expect("GulusGammamon is on the field");
        assert!(
            played.stack().contains(&"T-GAMMA".to_string()),
            "the [Gammamon] card became a digivolution card, got {:?}",
            played.stack()
        );
    }

    // With no [Gammamon]-name card anywhere the box could reach — not in the trash, and not among
    // the 2 cards it is about to mill — the place half is skipped ENTIRELY: the empty script asserts
    // the engine never even raises the gate. (restored; the rewrite kept only the boards
    // that DO have a [Gammamon].) Single variable vs. the positive test: same shape, no [Gammamon].
    #[test]
    fn on_play_mills_only_without_gammamon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.memory = 10; // above the play cost (5)
        g.players[0].hand = vec!["EX10-042".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        g.players[0].trash = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "the mill half still ran");
        assert_eq!(
            c.players[0].trash.len(),
            3,
            "the pre-existing trash card plus the 2 milled ones — nothing was placed out of the trash"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-042"))
            .expect("GulusGammamon is on the field");
        assert_eq!(
            played.stack(),
            vec!["EX10-042".to_string()],
            "no digivolution card was placed under it, got {:?}",
            played.stack()
        );
    }

    // [When Digivolving] engine-driven: the same shared body, reached via a real digivolve —
    // the placed card lands BENEATH the pre-existing digivolve source too.
    #[test]
    fn when_digivolving_engine_mills_and_places_gammamon() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &PLAIN, &SRC3]);
        let mut g = base();
        g.memory = 10; // above the digivolve cost (3)
        g.players[0].hand = vec!["EX10-042".into()];
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // Purple·Red Lv.3 digivolve source
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into()];
        g.players[0].trash = vec!["T-GAMMA".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            0,
            "milled both remaining deck cards"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack(),
            vec![
                "T-GAMMA".to_string(),
                "T-SRC3".to_string(),
                "EX10-042".to_string(),
            ],
            "the [Gammamon] card was placed as the BOTTOM digivolution card, got {:?}",
            host.stack()
        );
    }

    // [Your Turn][OPT] digivolve-into, engine-driven: a helper Tamer's `[Main]` adds a dv card to
    // GulusGammamon (host iid 1), which offers a cost-−1 digivolve into a trash [Regulusmon].
    #[test]
    fn under_placed_engine_offers_reduced_digivolve_from_trash() {
        let reg = Registry::new(vec![&CARD, &REGULUSMON, &STACKER, &FILLER]);
        let mut g = base();
        g.turn = 0; // [Your Turn]
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX10-042"])); // GulusGammamon, top matches REGULUSMON's line
        g.players[0].battle.push(inst(2, &["T-STACK"]));
        g.players[0].hand = vec!["T-FILLER".into()]; // the material the Tamer places under host 1
        g.players[0].trash = vec!["T-REG".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still on the board");
        assert_eq!(
            host.stack(),
            vec![
                "T-FILLER".to_string(),
                "EX10-042".to_string(),
                "T-REG".to_string(),
            ],
            "digivolved into the trash [Regulusmon] on top, got {:?}",
            host.stack()
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the [Regulusmon] left the trash"
        );
        assert_eq!(
            c.memory,
            10 - 3, // the digivolve line cost 4, discounted by 1 = 3 paid; activating [Main] is free
            "the digivolve paid its discounted cost (4 - 1 = 3)"
        );
    }

    // [Your Turn]: the very same dv-card addition on the OPPONENT's turn offers nothing. The
    // placement is driven from the opponent's side (`PlaceHandCardUnderAsDigivolution` reads the
    // HOST's owner's hand), so `Event::UnderPlaced` reaches GulusGammamon exactly as above — the
    // only variable changed vs. the positive test is whose turn it is. The empty script asserts the
    // engine never raises the digivolve gate. (restored.)
    #[test]
    fn under_placed_off_turn_no_op() {
        let reg = Registry::new(vec![&CARD, &REGULUSMON, &STACKER, &FILLER]);
        let mut g = base();
        g.turn = 1; // the OPPONENT's turn
        g.memory = -10; // memory is on p1's side
        g.players[0].battle.push(inst(1, &["EX10-042"]));
        g.players[1].battle.push(inst(2, &["T-STACK"])); // the opponent drives the placement
        g.players[0].hand = vec!["T-FILLER".into()]; // the host's OWNER's hand supplies the material
        g.players[0].trash = vec!["T-REG".into()]; // a legal digivolve-into target, deliberately unused
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still on the board");
        assert_eq!(
            host.stack(),
            vec!["T-FILLER".to_string(), "EX10-042".to_string()],
            "the dv card landed but no [Your Turn] digivolve followed, got {:?}",
            host.stack()
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-REG".to_string()],
            "the [Regulusmon] stayed in the trash on the opponent's turn"
        );
    }

    // Q749 (A): the place pool is the trash the mill produced. With an empty trash and a
    // [Gammamon] still on top of the deck the continuation has no candidate and asks nothing.
    #[test]
    fn the_place_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX10-042"]));
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-GAMMA".into(); 2];
        let answers = [Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-042".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_or_digivolve(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-place shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a [Gammamon] still in the deck is not a place candidate"
        );
    }

    // The −1 rides this digivolution's own operation: when the host cannot digivolve, no
    // reduction is left on the board for a later, unrelated digivolution to collect.
    #[test]
    fn a_barred_hand_digivolution_leaves_no_reduction_behind() {
        static RESTRICTER: CardDef = CardDef {
            number: "T-NODIGI",
            name: "Nodigimon",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Restrict {
                                iid: ctx.game.test_reference(1),
                                restriction: Restriction::Digivolve,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &REGULUSMON, &STACKER, &FILLER, &RESTRICTER]);
        let mut g = base();
        g.turn = 0;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX10-042"]));
        g.players[0].battle.push(inst(2, &["T-STACK"]));
        g.players[0].battle.push(inst(3, &["T-NODIGI"]));
        g.players[0].hand = vec!["T-FILLER".into(), "T-REG".into()]; // the material, then the hand target
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("EX10-042"),
            "the restriction barred the digivolution"
        );
        assert_eq!(c.memory, 10, "nothing was paid");
        assert_eq!(
            c.next_digivolve_discount, 0,
            "no reduction is parked for a later digivolution"
        );
    }
}
