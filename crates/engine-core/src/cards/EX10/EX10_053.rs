//! EX10-053 Regulusmon（レグルスモン） — Digimon / Purple·Red / Lv.5 / DP 10000 / play cost 10 / Ultimate / Virus /
//!   [Evil Dragon].
//! Digivolve: Purple/Red Lv.4: Cost 5 (§4-24 colour OR → two single-colour lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in name: Cost 5.
//! [Effect]
//!   ＜Rush＞ ＜Blocker＞
//!   [On Play] [When Digivolving] You may place up to 5 differently named Digimon cards with
//!     [Gammamon] in their names from your trash as this Digimon's bottom digivolution cards. Then,
//!     delete 1 of your opponent's Digimon with as much or less DP as this Digimon.
//!   [End of Your Turn] [Once Per Turn] If this Digimon has 5 or more digivolution cards, it may
//!     attack without suspending.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 1 memory.
//! [Security] (none)
//! Q&A: Q5136 — the [On Play][When Digivolving] delete runs EVEN IF you place 0 cards ("You may
//!   place …" is optional; the "Then, delete" is unconditional).
//!
//! Boxes (whole-card ownership):
//!
//! References: §16, §2-9.

use crate::card_query::catalog::ex10_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_053::ATTACK_GATE;
use crate::decision::prompt::catalog::ex10_053::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_053::PLACE_PICK;

fn is_gammamon_named(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GAMMAMON.matches(&d)
}

/// `[On Play]`/`[When Digivolving]` shared body.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "up to 5 DIFFERENTLY-named [Gammamon]-in-name Digimon from your trash" — build a distinct-name
    // candidate list (one trash index per first-seen name).
    let mut distinct: Vec<(usize, CardId)> = Vec::new(); // (trash index, card id)
    let mut seen_names: Vec<crate::NameIdentity<'static>> = Vec::new();
    {
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if let Some(def) = ctx.registry.get(c) {
                // "differently-named" compared as name IDENTITIES (完全同一名称).
                let key = def.name_identity();
                if is_gammamon_named(def) && !seen_names.contains(&key) {
                    seen_names.push(key);
                    distinct.push((i, c.clone()));
                }
            }
        }
    }
    // "up to 5" — a mass pick (label only, no yes/no gate). Skip the whole placement if none.
    if !distinct.is_empty() {
        let opts: Vec<CardId> = distinct.iter().map(|(_, c)| c.clone()).collect();
        let picks =
            ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, 5, &PLACE_PICK), &[])?;
        let chosen: Vec<usize> = picks
            .iter()
            .filter_map(|&j| distinct.get(j).map(|(i, _)| *i))
            .collect();
        if !chosen.is_empty() {
            return Ok(Outcome::then_sequence(
                vec![Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Selected,
                    player: p,
                    host: me.clone(),
                    indices: chosen,
                    below_top: false, // BOTTOM digivolution cards
                }],
                move |ctx, _applied| then_delete_by_live_dp(ctx, me),
            ));
        }
    }
    then_delete_by_live_dp(ctx, me)
}

fn then_delete_by_live_dp(ctx: &Ctx, me: Iid) -> RunResult {
    // The unconditional delete reads the post-placement effective DP (Q5136).
    let my_dp = ctx.game.dp(ctx.registry, &me);
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(my_dp),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid }]));
    }
    Ok(Outcome::Nothing)
}

/// `[End of Your Turn][Once Per Turn]`: with ≥5 digivolution cards, may attack without suspending.
fn end_of_turn_attack(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "5 or more digivolution cards" = stack length ≥ 6 (top card + 5 under-cards).
    let dv_count = crate::find_instance(ctx.game, &me)
        .and_then(|(pl, ix)| ctx.game.battle(pl).nth(ix))
        .map_or(0, |inst| inst.digivolution_len());
    if dv_count < 5 {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: false,
    }]))
}

/// inherited `[Your Turn][Once Per Turn]`: when an opponent's Digimon is deleted on your turn, +1
/// memory.
fn inherited_deletion_memory(ctx: &Ctx) -> RunResult {
    if !opponent_digimon_deleted_on_your_turn(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-053",
    name: "レグルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: Lv.4 with [Gammamon] in name: Cost 5.
        DigivolveReq {
            level: Some(4),
            cost: 5,
            name: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL_DRAGON],
    properties: &[Property::Rush, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のデジモンが消滅したとき、メモリー+1。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，内存值+1。",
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
                "[On Play] [When Digivolving] You may place up to 5 differently named Digimon cards with [Gammamon] in their names from your trash as this Digimon's bottom digivolution cards. Then, delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【登場時】【進化時】自分のトラッシュから、名称に「ガンマモン」を含み、名称の異なるデジモンカード5枚までをこのデジモンの進化元の下に置ける。その後、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方廢卡區中，可將至多5張名稱包含「伽馬獸」、名稱不同的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】可以从我方的废弃区中，将最多5张名称中包含“伽马兽”且名称不同的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If this Digimon has 5 or more digivolution cards, it may attack without suspending.",
                "【自分のターン終了時】[ターンに1回]このデジモンの進化元が5枚以上なら、このデジモンでレストせずにアタックできる。",
                "【我方回合結束時】［每回合1次］若此數碼寶貝的進化元卡有5張以上，此數碼寶貝可以不置為休息狀態進行攻擊。",
                "【我方的回合结束时】[每回合1次]若此数码宝贝持有5张或更多进化源，则可以不将此数码宝贝转换为休息状态而进行攻击。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| end_of_turn_attack(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_deletion_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMA_A: CardDef = CardDef {
        number: "T-GAMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GAMMA_B: CardDef = CardDef {
        number: "T-GAMB",
        name: "Blackガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GAMMA_DP: CardDef = CardDef {
        number: "T-GDP",
        name: "Boostガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(6000)]),
        }],
        ..CardDef::EMPTY
    };
    static SEED: CardDef = CardDef {
        number: "T-SEED",
        name: "Seedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_SMALL: CardDef = CardDef {
        number: "T-FS",
        name: "Foesmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FB",
        name: "Foebig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A plain host Digimon (for the inherited-box test's carrier).
    static HOST_CARD: CardDef = CardDef {
        number: "T-HOSTD",
        name: "Hostdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` deletes a hardcoded opponent iid — a deterministic way to raise
    // `Event::Deleted` for the inherited-box engine test, without staging a full battle.
    static DELETER: CardDef = CardDef {
        number: "T-DELETER",
        name: "Deletermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    #[test]
    fn trash_selection_also_sets_reverse_placement_order() {
        let reg = Registry::new(vec![&CARD, &GAMMA_A, &GAMMA_B]);
        let mut g = base_game();
        g.memory = 20;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![GAMMA_A.number.into(), GAMMA_B.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1]);
        assert_eq!(
            e.resume(Answer::Indices(vec![1, 0])),
            StepResult::Idle,
            "no second placement-order question after selecting the public trash cards"
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec![
                GAMMA_A.number.to_string(),
                GAMMA_B.number.to_string(),
                CARD.number.to_string()
            ]
        );
        assert!(e.committed().players[0].trash.is_empty());
    }

    // [On Play] engine-driven: place up to 5 differently-named [Gammamon]-name cards from the trash
    // (dedups by name — two "Gammamon" copies offer one slot), then delete 1 opponent ≤10000 DP.
    // (The DP ceiling itself is proven by `delete_only_within_dp` below — here the 15000 DP foe
    // surviving is NOT evidence of exclusion, since the script never picks it either way.)
    #[test]
    fn on_play_engine_places_distinct_and_deletes_within_dp() {
        let reg = Registry::new(vec![&CARD, &GAMMA_A, &GAMMA_B, &SEED, &FOE_SMALL, &FOE_BIG]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-053".into()];
        // trash has TWO "Gammamon" + ONE "BlackGammamon" + a non-Gammamon: distinct names = 2.
        g.players[0].trash = vec![
            "T-GAMA".into(),
            "T-GAMA".into(),
            "T-GAMB".into(),
            "T-SEED".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-FS"])); // 6000 DP ≤ 10000
        g.players[1].battle.push(inst(11, &["T-FB"])); // 15000 DP > 10000
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // place both distinct names (only 2 offered)
                Answer::Iids(vec![10]),      // delete the ≤10000 opponent
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-GAMA".to_string(), "T-SEED".to_string()],
            "the placed [Gammamon]/[BlackGammamon] left the trash; the dup + non-Gammamon stayed"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-053"))
            .expect("Regulusmon is on the field");
        assert!(
            played.stack().contains(&"T-GAMA".to_string())
                && played.stack().contains(&"T-GAMB".to_string()),
            "both distinct-named cards became digivolution cards, got {:?}",
            played.stack()
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤10000 DP foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 DP foe was never a candidate, so it survives"
        );
    }

    #[test]
    fn placed_inherited_dp_raises_the_delete_cap_before_the_pause() {
        let reg = Registry::new(vec![&CARD, &GAMMA_DP, &FOE_BIG]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-053".into()];
        g.players[0].trash = vec!["T-GDP".into()];
        g.players[1].battle.push(inst(11, &["T-FB"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_raised_cap = false;
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0]), Answer::Iids(vec![11])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    saw_raised_cap = options.contains(&11);
                }
            },
        );
        assert!(
            saw_raised_cap,
            "the placed inherited +6000 makes the 15000-DP foe legal"
        );
    }

    // box #1 [When Digivolving] (real drive): the same body, reached by a real digivolve off a Red
    // Lv.4 source (the printed Red OR-line, cost 5).
    #[test]
    fn when_digivolving_engine_places_distinct_and_deletes_within_dp() {
        let reg = Registry::new(vec![&CARD, &GAMMA_A, &GAMMA_B, &SEED, &FOE_SMALL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SEED"])); // Red Lv.4 digivolve source
        g.players[0].hand = vec!["EX10-053".into()];
        g.players[0].deck = vec!["T-SEED".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-GAMA".into(), "T-GAMB".into()];
        g.players[1].battle.push(inst(10, &["T-FS"])); // 6000 DP ≤ 10000
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0, 1]), // place both distinct names
                Answer::Iids(vec![10]),      // delete the ≤10000 opponent
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved host");
        assert_eq!(host.stack_top().map(String::as_str), Some("EX10-053"));
        assert!(
            host.stack().contains(&"T-GAMA".to_string())
                && host.stack().contains(&"T-GAMB".to_string()),
            "both distinct-named trash cards became digivolution cards, got {:?}",
            host.stack()
        );
        assert!(c.players[0].trash.is_empty(), "both left the trash");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] deleted the ≤10000 DP foe"
        );
    }

    // "with as much or LESS DP as this Digimon" — the ceiling EXCLUDES, it is not merely unchosen.
    // The only opponent Digimon is 15000 DP vs Regulusmon's 10000, so `Filter::max_dp` empties the
    // candidate pool and `choose_iids` returns without asking. The placement step still runs and is
    // asserted, which proves the effect reached the delete step rather than bailing out early.
    // REVERT-PROOF: drop `.max_dp(my_dp)` and the foe becomes the forced single candidate — the
    // engine raises a ChooseDigimon pause that this script has no answer for, and `act_scripted`
    // fails on the unscripted pause.
    #[test]
    fn delete_only_within_dp() {
        let reg = Registry::new(vec![&CARD, &GAMMA_A, &FOE_BIG]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-053".into()];
        g.players[0].trash = vec!["T-GAMA".into()];
        g.players[1].battle.push(inst(11, &["T-FB"])); // 15000 DP > 10000 → above the ceiling
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0])], // place the one [Gammamon]; NO delete answer follows
        );
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-053"))
            .expect("Regulusmon is on the field");
        assert!(
            played.stack().contains(&"T-GAMA".to_string()),
            "the placement ran, so the effect did reach the delete step: {:?}",
            played.stack()
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 DP foe is above this Digimon's DP, so it was never deletable"
        );
    }

    // [End of Your Turn] engine-driven: with ≥5 digivolution cards, this Digimon may attack the
    // player without suspending — reached via `Action::Pass` (the turn-ending action).
    #[test]
    fn end_of_turn_engine_attacks_without_suspending() {
        let reg = Registry::new(vec![&CARD, &GAMMA_A]);
        let mut g = base_game();
        // 5 under-cards + the top = 6-length stack (≥5 digivolution cards).
        g.players[0].battle.push(inst(
            1,
            &["T-GAMA", "T-GAMA", "T-GAMA", "T-GAMA", "T-GAMA", "EX10-053"],
        ));
        // No opponent Digimon → the player is the only legal attack target. A weak security card
        // (DP 1000 ≪ Regulusmon's 10000) so the security check resolves without a further decision.
        g.players[1].security = vec!["T-GAMA".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Bool(true), // this card's own "may attack" gate
                Answer::Number(1),  // the engine's attack-target mode pick: 0=decline, 1=player
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the attack checked (and cleared) the lone security card"
        );
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the attacker is still on the board");
        assert!(
            !attacker.suspended,
            "the [End of Your Turn] attack did not suspend the attacker"
        );
    }

    // "If this Digimon has 5 or more digivolution cards" — below the threshold the box asks NOTHING.
    // Only the dv count differs from the passing sibling above; the empty script is the assertion.
    // REVERT-PROOF: relax `dv_count < 5` to `dv_count < 1` and the activation gate prompts on this
    // 2-dv-card stack, which `act_scripted` reports as an unscripted pause.
    #[test]
    fn end_of_turn_no_attack_below_five_dv() {
        let reg = Registry::new(vec![&CARD, &GAMMA_A]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-GAMA", "T-GAMA", "EX10-053"])); // only 2 digivolution cards
        g.players[1].security = vec!["T-GAMA".into()];
        g.players[1].deck = vec!["T-GAMA".into(); 3]; // the receiving player draws at turn start
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no [End of Your Turn] attack happened, so security is untouched"
        );
        let holder = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Digimon is still on the board");
        assert!(
            !holder.suspended,
            "it never attacked, so it never suspended"
        );
    }

    // inherited [Your Turn][OPT] engine-driven: an opponent Digimon deleted on your turn → +1 memory.
    #[test]
    fn inherited_engine_gains_memory_on_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &HOST_CARD, &DELETER, &FOE_SMALL]);
        let mut g = base_game();
        g.turn = 0; // your turn
        g.memory = 5; // below the clamp ceiling (10), so the +1 gain is observable
        g.players[0].battle.push(inst(1, &["EX10-053", "T-HOSTD"])); // Regulusmon buried under a host
        g.players[0].battle.push(inst(2, &["T-DELETER"]));
        g.players[1].battle.push(inst(10, &["T-FS"])); // the DELETER's hardcoded target
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Digimon was deleted"
        );
        assert_eq!(
            c.memory, 6,
            "the inherited box gained 1 memory on the opponent's deletion"
        );
    }
}
