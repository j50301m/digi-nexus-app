//! ST24-04 Agumon（アグモン） — Yellow/Red Digimon, Lv.3, DP 1000, play cost 3, Rookie,
//! [Dinosaur][DATA SQUAD], Vaccine, rarity R.
//! Digivolve: Yellow/Red Lv.2: Cost 1  + [Koromon]: Cost 0 / Lv.2 w/[DATA SQUAD] trait: Cost 0 (the
//!            [Special Digivolution Condition] alternatives).
//! Effect: [Special Digivolution Condition] [Digivolve] [Koromon]/Lv.2 w/[DATA SQUAD] trait:
//!         Cost 0
//!         [When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1
//!         [DATA SQUAD] trait card to the hand and place 1 such card face down under any of
//!         your [DATA SQUAD] trait Tamers. Return the rest to the bottom of the deck.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! JA effect: 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴
//!            「セイバーズ」を持つカード1枚を手札に加え、1枚を特徴「セイバーズ」を持つ自分の
//!            テイマーの下に裏向きで置く。残りはデッキの下に戻す。
//! JA inherited: 【自分のターン】このデジモンをDP+2000。

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st24_04::GROUP_DATA_SQUAD_TO_HAND;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st24_04::GROUP_DATA_SQUAD_UNDER_TAMER;

use crate::decision::prompt::catalog::st24_04::REVEAL_HAND_PROMPT;
use crate::decision::prompt::catalog::st24_04::REVEAL_STORE_PROMPT;
use crate::decision::prompt::catalog::st24_04::STORE_TAMER_PICK;

/// The controller's battle-area Tamers with the [DATA SQUAD] trait (storage targets).
fn ds_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer() && data_squad(&d, &crate::card_query::catalog::st24_04::TRAIT_EXACT_1)
            })
        })
        .map(|inst| inst.iid())
        .collect()
}

// [When Moving] [On Play] Reveal top 3; add 1 [DATA SQUAD] card to hand, place 1 such card
// face down under a [DATA SQUAD] Tamer, rest to the deck bottom.
fn reveal_route(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // The full revealed set in display order (index 0 = deck top = owned reveal routing offset 0) so
            let ds_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |argument_0| {
                data_squad(
                    argument_0,
                    &crate::card_query::catalog::st24_04::TRAIT_EXACT_1,
                )
            });
            // ONE window: the hand add (mandatory when a candidate exists) and the face-down
            // place are roles over the same [DATA SQUAD] candidates — "a card can't go to both places"
            // is the window's unconditional cross-role exclusion, and a lone candidate drains the place
            // role. The place role exists only with a [DATA SQUAD] Tamer to put it under (§1-3-2);
            // WHICH Tamer stays a separate question.
            let tamers = ds_tamers(ctx);
            let mut roles = vec![RevealRoleSpec {
                label: REVEAL_HAND_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_DATA_SQUAD_TO_HAND.clone()),
                    eligible: ds_offsets.clone(),
                    min: 1,
                    max: 1,
                }],
            }];
            if !tamers.is_empty() {
                roles.push(RevealRoleSpec {
                    label: REVEAL_STORE_PROMPT.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_DATA_SQUAD_UNDER_TAMER.clone()),
                        eligible: ds_offsets,
                        min: 1,
                        max: 1,
                    }],
                });
            }
            let sets = ctx.pick_roles_from_revealed_prompt(&reveal, roles, &REVEAL_ROLES_WINDOW)?;
            let to_hand: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            let store: Vec<DeckOffset> = sets.get(1).cloned().unwrap_or_default();
            let mut to_under_tamer = None;
            if !store.is_empty() {
                let tamer = if tamers.len() == 1 {
                    tamers.first().cloned()
                } else {
                    ctx.with_revealed(
                        &reveal,
                        ctx.pick_from_iids_prompt(tamers, 1, 1, &STORE_TAMER_PICK),
                    )?
                    .into_iter()
                    .next()
                };
                if let Some(tamer) = tamer {
                    to_under_tamer = Some((tamer, store));
                }
            }
            Ok(Outcome::Sequence(vec![{
                let mut routes = vec![RevealRoute::Hand(to_hand)];
                if let Some((host, offsets)) = to_under_tamer {
                    routes.push(RevealRoute::Under {
                        host,
                        offsets,
                        face_down: true,
                        tamer_only: true,
                    });
                }
                Op::RouteRevealed {
                    batch,
                    routes,
                    rest: RevealRemainder::DeckBottom,
                }
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST24-04",
    name: "アグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("コロモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 [DATA SQUAD] trait card to the hand and place 1 such card face down under any of your [DATA SQUAD] trait Tamers. Return the rest to the bottom of the deck.",
            "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「セイバーズ」を持つカード1枚を手札に加え、1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置く。残りはデッキの下に戻す。",
            "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「拯救隊」特徵的卡片1張加入手牌、1張背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面。其餘卡片放回卡組下面。",
            "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“拯救队”特征的卡牌加入手牌，1张拥有“拯救队”特征的卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_route(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_route(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DS_A: CardDef = CardDef {
        number: "T-DSA",
        name: "Squadmon A",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static DS_B: CardDef = CardDef {
        number: "T-DSB",
        name: "Squadmon B",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DS_TAMER: CardDef = CardDef {
        number: "T-DST",
        name: "Squadtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // The exact-name digivolve source: a plain "Koromon" Lv.2 (NO [DATA SQUAD] trait, so the
    // bare-name line is the only cost-0 one).
    static KORO: CardDef = CardDef {
        number: "T-KORO",
        name: "コロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A "Koromon X" Lv.2 — name CONTAINS Koromon but §2-3-1-2 exact-name must reject it,
    // leaving only the yellow colour line (cost 1).
    static KORO_X: CardDef = CardDef {
        number: "T-KOROX",
        name: "コロモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &DS_A, &DS_B, &FILLER, &DS_TAMER, &KORO, &KORO_X,
        ])
    }

    // [On Play]: two [DATA SQUAD] cards among the top 3 → one to the hand, one face down
    // under the [DATA SQUAD] Tamer, the filler to the deck bottom — one owned reveal routing op.
    #[test]
    fn on_play_routes_one_to_hand_and_one_under_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-DST"]));
        g.players[0].hand = vec!["ST24-04".into()];
        // tail = top: top3 (top→down) = T-DSA(o0), T-DSB(o1), T-F(o2).
        g.players[0].deck = vec!["T-F".into(), "T-DSB".into(), "T-DSA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // ONE window: the to-hand role and the under-Tamer role over the same two offsets.
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseRevealedRoles { options, roles, .. }) => {
                assert_eq!(options.len(), 3, "the full revealed set is shown");
                assert_eq!(
                    roles.first().map(|role| role.label.clone()),
                    Some(REVEAL_HAND_PROMPT.text().clone())
                );
                assert_eq!(
                    roles
                        .get(1)
                        .and_then(|role| role.groups.first())
                        .map(|g| g.eligible.clone()),
                    Some(vec![0, 1]),
                    "the place role carries the FULL [DATA SQUAD] set — exclusion is the window's"
                );
            }
            other => panic!("expected ChooseRevealedRoles, got {other:?}"),
        }
        // The same card for both roles is rejected (the window's unconditional exclusion) …
        r = e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![0]]));
        assert_eq!(r, StepResult::AwaitDecision, "double-take must not resolve");
        // … and the disjoint answer resolves.
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        ); // one Tamer: no pick
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DSA".to_string())
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-DSB".to_string()]),
            "the second [DATA SQUAD] card went face down under the Tamer"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-F".to_string()],
            "the rest returned to the deck bottom"
        );
    }

    // No [DATA SQUAD] Tamer in play: the under-Tamer half is skipped — hand-only routing,
    // the unplaced [DATA SQUAD] card returns to the deck bottom with the filler.
    #[test]
    fn on_play_without_ds_tamer_routes_hand_only() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST24-04".into()];
        g.players[0].deck = vec!["T-F".into(), "T-DSB".into(), "T-DSA".into()];
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0]])),
            StepResult::Idle,
            "no under-Tamer role without a [DATA SQUAD] Tamer"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DSA".to_string())
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-F".to_string(), "T-DSB".to_string()],
            "both unrouted cards returned to the deck bottom in revealed order"
        );
    }

    // §4-17-1 / Appendix A: the breeding→battle MOVE fires `[When Moving]` with the same
    // dual routing as `[On Play]`.
    #[test]
    fn fires_on_breeding_move() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-DST"]));
        g.players[0].breeding.push(inst(7, &["ST24-04"]));
        g.players[0].deck = vec!["T-F".into(), "T-DSB".into(), "T-DSA".into()];
        let mut e = Engine::new(g, &reg);
        // Breeding → Main: the §6-4 mode choice pauses; answer "move" (index 1).
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseRevealedRoles { roles, .. })
                    if roles.first().map(|role| &role.label) == Some(&REVEAL_HAND_PROMPT)
            ),
            "[When Moving] fired the reveal"
        );
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "the breeding Digimon moved to battle"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DSA".to_string())
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-DSB".to_string()])
        );
    }

    // §2-3-1-2 `[Koromon]` exact-name line: digivolving from "Koromon" offers BOTH the
    // bare-name cost 0 and the colour cost 1 (a real mode choice); from "Koromon X" (name
    // contains, NOT exact) only the colour line remains — a forced cost-1 digivolve.
    #[test]
    fn koromon_line_is_exact_name_and_costs_zero() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-KORO"])];
        g.players[0].hand = vec!["ST24-04".into()];
        g.players[0].deck = vec!["T-F".into(); 5];
        let mut e = Engine::new(g, &reg);
        // Two distinct costs {0, 1} → a mode prompt; choose the cheap line (sorted index 0),
        // then the [On Play]-less digivolve runs the [When Moving]/[On Play]-free reveal? No —
        // digivolving fires no box here (the card has no [When Digivolving]), so it ends.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "a real 0-vs-1 mode choice");
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-KORO", "ST24-04"]);
        assert_eq!(c.memory, 5, "the [Koromon] line costs 0");

        // "Koromon X": the exact-name line must NOT light up — only the colour line (1).
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-KOROX"])];
        g.players[0].hand = vec!["ST24-04".into()];
        g.players[0].deck = vec!["T-F".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "one satisfied line — no mode prompt"
        );
        assert_eq!(e.committed().memory, 4, "paid the colour line's 1");
    }

    // Inherited [Your Turn] +2000 DP: on the controller's turn only.
    #[test]
    fn inherited_dp_only_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["ST24-04", "T-DSA"])];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "2000 + inherited 2000 on your turn"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "no inherited bonus on the opponent's turn"
        );
    }
}
