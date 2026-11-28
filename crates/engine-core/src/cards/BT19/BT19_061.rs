//! BT19-061 RaptorSparrowmon（ラプタースパロウモン） — Digimon / Black·Purple / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Cyborg]·[Xros Heart].
//! Digivolve: Black Lv.3: Cost 3 / Purple Lv.3: Cost 3 (the two single-colour OR lines of the printed
//!   "Black/Purple" cost-area requirement, §4-24 — NEVER one `&[Black,Purple]` AND line). PLUS
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Xros Heart] trait: Cost 2.
//! [Effect]
//!   This card is also treated as [Sparrowmon] for DigiXros.
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Xros Heart]
//!     or [Blue Flare] trait among them to the hand. Trash the rest.
//!   [On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your
//!     hand or trash under any of your Tamers.
//! [Inherited] [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Collision＞.
//! [Security] (none)
//! Q&A: Q3118 — the reveal-add is mandatory: add as many matching cards to the hand as possible (here a
//!   single card). Q3119 — asked whether BT10-013 [Shoutmon X5]'s ＜Material Save 3＞ (its DigiXros
//!   requirements name [Sparrowmon]) may place this card under a Tamer. Verbatim answer: "No, you
//!   can't. This card is only treated as [Sparrowmon] for a DigiXros."

use crate::card_query::catalog::bt19_061 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_061::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_061::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_061::PLACE_TAMER_PICK;

/// A card (any type) with the [Xros Heart] OR [Blue Flare] trait — the reveal-add filter.
fn xros_or_blue_flare_any(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1) || c.matches_trait(&query::PRINTED_2)
}

/// A Digimon card with the [Xros Heart] OR [Blue Flare] trait — the [On Deletion] place-under filter.
fn xros_or_blue_flare_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_061::PRINTED_1.matches(&d)
            || crate::card_query::catalog::bt19_061::PRINTED_2.matches(&d))
}

// Inherited [Your Turn]: the carrier gains ＜Collision＞ while its top has the [Xros Heart] trait.
fn xros_heart_collision_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_061::PRINTED_1.matches(&d))
}

// [On Play] / [When Digivolving]: reveal top 3, add 1 [Xros Heart]/[Blue Flare] card to hand, trash rest.
fn reveal_add(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, xros_or_blue_flare_any)
}

/// Where a place-under candidate sits.
enum Source {
    Hand(usize),
    Trash(usize),
}

// [On Deletion]: you may place 1 [Xros Heart]/[Blue Flare] Digimon from hand or trash under a Tamer.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Source, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_or_blue_flare_digimon) {
            cands.push((Source::Hand(i), c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_or_blue_flare_digimon) {
            cands.push((Source::Trash(i), c.clone()));
        }
    }
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(src, _)| match src {
                Source::Hand(_) => CardZone::Hand,
                Source::Trash(_) => CardZone::Trash,
            })
            .collect();
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((selected, tamer)) = ctx.choose_cards_and_host(
            opts,
            zones,
            (1, 1),
            &tamers,
            false,
            &PLACE_PICK,
            &PLACE_TAMER_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&pos) = selected.first() else {
            return Ok(Outcome::Nothing);
        };
        let op = match cands.into_iter().nth(pos) {
            Some((Source::Hand(index), _)) => Op::PlaceUnderTamerFromHand {
                tamer,
                hand_indices: vec![index],
            },
            Some((Source::Trash(trash_index), _)) => Op::PlaceTrashCardUnderTamer {
                player: p,
                trash_index,
                tamer,
            },
            None => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-061",
    name: "ラプタースパロウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    // "also treated as [Sparrowmon] FOR DIGIXROS" (Q3119) — scoped, read only by a material slot.
    xros_also_named: &["スパロウモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Xros Heart] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::XROS_HEART],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: xros_heart_collision_condition,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under any of your Tamers.",
                "【消滅時】自分の手札/トラッシュから、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置ける。",
                "【消滅時】從我方手牌/廢卡區中，可將1張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】可以从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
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
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Xros Heart] or [Blue Flare] trait among them to the hand. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「クロスハート」/「ブルーフレア」を持つカード1枚を手札に加える。残りは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張擁有「Xros Heart」/「Blue Flare」特徵的卡片加入手牌。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“Xros Heart”/“蓝色闪耀”特征的卡牌加入手牌。剩余的卡牌丢弃。",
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
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add(ctx),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "Blueflaremon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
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

    /// Q3119 — "This card is only treated as [Sparrowmon] for a DigiXros." No printed card
    /// makes an exact-[Sparrowmon] read today, so the synthetic CONSUMER below stands in for one: it
    /// is the shape (a `[Digivolve] [Sparrowmon]` line) an unconditional alias would wrongly answer.
    #[test]
    fn sparrowmon_alias_applies_only_to_digixros() {
        // Reads the name OUTSIDE DigiXros: a printed `[Digivolve] [Sparrowmon]: Cost 3` line.
        static CONSUMER: CardDef = CardDef {
            number: "T-SC061",
            name: "スパロウモンconsumermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[DigivolveReq {
                name_exact: Some("スパロウモン"),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // Reads the name INSIDE DigiXros: a §7-2 material slot naming [Sparrowmon].
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH061",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["スパロウモン"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CONSUMER, &XROS_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-061"]));
        g.players[0].hand = vec!["T-SC061".into(), "T-XH061".into()];
        g.players[0].deck = vec!["BT19-061".into(), "BT19-061".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "outside DigiXros this card is not a [Sparrowmon], so a `[Digivolve] [Sparrowmon]` \
             line must not accept it (Q3119)"
        );
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 1,
                materials: Vec::new(),
            }),
            "a §7-2 [Sparrowmon] material slot still accepts this card"
        );
        // NON-DISCRIMINATING, stated so it is not mistaken for evidence: a material slot reads the
        // name with CONTAINS and "RaptorSparrowmon" already contains "Sparrowmon", so the DigiXros
        // half holds with or without the alias (the BT11-015 caveat).
        assert!(
            !test_name_is(&CARD, "スパロウモン"),
            "the alias must not answer an exact-name read outside DigiXros"
        );
        assert!(
            test_name_is(&CARD, "ラプタースパロウモン"),
            "its own name still matches"
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3)
        );
        assert!(CARD.digivolve.iter().any(|r| {
            r.colors.is_empty() && r.level == Some(3) && r.cost == 2 && r.traits == ["クロスハート"]
        }));
    }

    // Inherited [Your Turn]: a [Xros Heart] carrier gains ＜Collision＞; a plain carrier doesn't.
    #[test]
    fn inherited_collision_only_with_xros_heart_carrier() {
        let reg = Registry::new(vec![&CARD, &XH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-061", "T-XH"])); // carrier top = [Xros Heart]
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "[Xros Heart] carrier gains ＜Collision＞"
        );
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["BT19-061", "T-F"])); // carrier top = plain
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Collision),
            "no [Xros Heart] → no ＜Collision＞"
        );
    }

    // [On Play]: reveal top 3, add the single [Xros Heart] card to hand, trash the rest.
    #[test]
    fn on_play_reveals_adds_xros_heart_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &XH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-061".into()];
        // tail = top: top3 = FILLER, XH, FILLER (only XH matches → forced add).
        g.players[0].deck = vec!["T-F".into(), "T-XH".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XH"),
            "the [Xros Heart] card was added to hand"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-F").count() >= 1,
            "the rest were trashed"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-XH"),
            "left the deck"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same reveal-add-trash-rest body, driven by a real digivolve.
    #[test]
    fn when_digivolving_reveals_adds_xros_heart_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &SRC3, &XH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // Lv.3 black digivolve source
        g.players[0].hand = vec!["BT19-061".into()];
        // deck top→bottom: §8-1-3 draw takes the very top first, then the revealed top 3.
        g.players[0].deck = vec![
            "T-F".into(),  // bottom / revealed offset 2
            "T-XH".into(), // revealed offset 1 (matches)
            "T-F".into(),  // revealed offset 0
            "T-F".into(),  // §8-1-3 digivolve draw takes this (the very top)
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
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XH"),
            "the [Xros Heart] card was added to hand via [When Digivolving]"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-F").count() >= 2,
            "the rest were trashed"
        );
    }

    // [On Deletion]: place a [Blue Flare] Digimon from hand under the Tamer.
    #[test]
    fn on_deletion_places_blue_flare_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BLUE_FLARE, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-061"])); // deletion target
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer
        g.players[0].hand = vec!["T-BF".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("selection").kind,
                    );
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] placed under the Tamer"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BF"),
            "left the hand"
        );
    }
}
