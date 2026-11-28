//! ST23-06 Gekkomon（ゲッコーモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie,
//! [Reptile/Glowing Dawn/BEATBREAK], Data.
//! Digivolve: Green Lv.2: Cost 0  + Lv.2 w/[Glowing Dawn] trait: Cost 0
//!
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[Glowing Dawn] trait: Cost 0
//!         [When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1
//!         [Glowing Dawn] trait card to the hand and place 1 such card face down under any of
//!         your [Glowing Dawn] trait Tamers. Return the rest to the bottom of the deck.
//! Inherited: ＜Piercing＞ (When this Digimon deletes your opponent's Digimon in battle while
//!            attacking, it checks security before the attack ends.)
//! Security: (none)
//! JA effect: 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴
//!            「グローイングドーン」を持つカード1枚を手札に加え、1枚を特徴「グローイングドーン」を
//!            持つ自分のテイマーの下に裏向きで置く。残りはデッキの下に戻す。

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st23_06::GROUP_GLOWING_DAWN_TO_HAND;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st23_06::GROUP_GLOWING_DAWN_UNDER_TAMER;

use crate::decision::prompt::catalog::st23_06::REVEAL_HAND_PROMPT;
use crate::decision::prompt::catalog::st23_06::REVEAL_STORE_PROMPT;
use crate::decision::prompt::catalog::st23_06::STORE_TAMER_PICK;

/// The controller's battle-area Tamers with the [Glowing Dawn] trait (storage targets).
fn gd_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer()
                    && glowing_dawn(&d, &crate::card_query::catalog::st23_06::TRAIT_EXACT_1)
            })
        })
        .map(|inst| inst.iid())
        .collect()
}

// [When Moving] [On Play] Reveal top 3; add 1 [Glowing Dawn] card to hand, place 1 such card
// face down under a [Glowing Dawn] Tamer, rest to the deck bottom.
fn reveal_route(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // The full revealed set in display order (index 0 = deck top = owned reveal routing offset 0) so
            let gd_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |argument_0| {
                glowing_dawn(
                    argument_0,
                    &crate::card_query::catalog::st23_06::TRAIT_EXACT_1,
                )
            });
            // ONE window: the hand add (mandatory when a candidate exists) and the face-down
            // place are roles over the same [Glowing Dawn] candidates — "a card can't go to both places"
            // is the window's unconditional cross-role exclusion, and a lone candidate drains the place
            // role. The place role exists only with a [Glowing Dawn] Tamer to put it under (§1-3-2);
            // WHICH Tamer stays a separate question.
            let tamers = gd_tamers(ctx);
            let mut roles = vec![RevealRoleSpec {
                label: REVEAL_HAND_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_GLOWING_DAWN_TO_HAND.clone()),
                    eligible: gd_offsets.clone(),
                    min: 1,
                    max: 1,
                }],
            }];
            if !tamers.is_empty() {
                roles.push(RevealRoleSpec {
                    label: REVEAL_STORE_PROMPT.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_GLOWING_DAWN_UNDER_TAMER.clone()),
                        eligible: gd_offsets,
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
    number: "ST23-06",
    name: "ゲッコーモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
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
            level: Some(2),
            cost: 0,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::REPTILE,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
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
            "[When Moving] [On Play] Reveal the top 3 cards of your deck. Among them, add 1 [Glowing Dawn] trait card to the hand and place 1 such card face down under any of your [Glowing Dawn] trait Tamers. Return the rest to the bottom of the deck.",
            "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚を手札に加え、1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置く。残りはデッキの下に戻す。",
            "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「灼熱黎明」特徵的卡片1張加入手牌、1張背面朝上放置在我方擁有「灼熱黎明」特徵的馴獸師下面。其餘卡片放回卡組下面。",
            "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光辉黎明”特征的卡牌加入手牌，1张拥有“光辉黎明”特征的卡牌正面朝下置于我方拥有“光辉黎明”特征的驯兽师最下方。剩余的卡牌放回到卡组最下方。",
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GD_A: CardDef = CardDef {
        number: "T-GDA",
        name: "Glowmon A",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static GD_B: CardDef = CardDef {
        number: "T-GDB",
        name: "Glowmon B",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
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
    static GD_TAMER: CardDef = CardDef {
        number: "T-GDT",
        name: "Glowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GD_A, &GD_B, &FILLER, &GD_TAMER])
    }

    // [On Play]: two [Glowing Dawn] cards among the top 3 → one to the hand, one face down
    // under the [Glowing Dawn] Tamer, the filler to the deck bottom — one owned reveal routing op.
    #[test]
    fn on_play_routes_one_to_hand_and_one_under_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-GDT"]));
        g.players[0].hand = vec!["ST23-06".into()];
        // tail = top: top3 (top→down) = T-GDA(o0), T-GDB(o1), T-F(o2).
        g.players[0].deck = vec!["T-F".into(), "T-GDB".into(), "T-GDA".into()];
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
                    "the place role carries the FULL [Glowing Dawn] set — exclusion is the window's"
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
                .any(|card| card.number() == &"T-GDA".to_string())
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-GDB".to_string()]),
            "the second [Glowing Dawn] card went face down under the Tamer"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-F".to_string()],
            "the rest returned to the deck bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST23-06")),
            "Gekkomon was played"
        );
    }

    // No [Glowing Dawn] Tamer in play: the under-Tamer half is skipped — hand-only routing,
    // the unplaced [Glowing Dawn] card returns to the deck bottom with the filler.
    #[test]
    fn on_play_without_gd_tamer_routes_hand_only() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST23-06".into()];
        g.players[0].deck = vec!["T-F".into(), "T-GDB".into(), "T-GDA".into()];
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0]])),
            StepResult::Idle,
            "no under-Tamer role without a [Glowing Dawn] Tamer"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GDA".to_string())
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-F".to_string(), "T-GDB".to_string()],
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
        g.players[0].battle.push(inst(5, &["T-GDT"]));
        g.players[0].breeding.push(inst(7, &["ST23-06"]));
        g.players[0].deck = vec!["T-F".into(), "T-GDB".into(), "T-GDA".into()];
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
                .any(|card| card.number() == &"T-GDA".to_string())
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-GDB".to_string()])
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
