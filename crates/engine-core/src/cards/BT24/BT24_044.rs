//! BT24-044 Muchomon（ムーチョモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Avian].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [On Play] You may suspend 1 level 6 or lower Digimon. If this effect suspended your Digimon,
//!     reveal the top 3 cards of your deck. Add 1 [Shoto Kazama] and 1 card with [Avian] or [Bird]
//!     in any of its traits or the [Vortex Warriors] trait among them to the hand. Return the rest
//!     to the bottom of the deck.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in
//!   battle, gain 1 memory.
//! [Security] (none)
//! Q&A: Q5632 — EITHER side's Digimon may be suspended. Q5633 — a simultaneous mutual deletion
//!   does not trigger the inherited box.

use crate::card_query::catalog::bt24_044 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_044::GROUP_SHOTO_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_044::GROUP_BIRD_VORTEX_ADD;

use crate::decision::prompt::catalog::bt24_044::ADD_BIRD_PICK;
use crate::decision::prompt::catalog::bt24_044::ADD_SHOTO_PICK;
use crate::decision::prompt::catalog::bt24_044::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt24_044::SUSPEND_PICK;

/// 「特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つカード」 (any card type) — the
/// fragment read plus the exact team trait.
fn bird_or_vortex(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
        || c.matches_trait(&query::TRAIT_EXACT_VORTEX_WARRIORS)
}

/// `[On Play]`: the optional suspend, then the own-side reveal branch.
fn suspend_then_reveal(ctx: &ActivationCtx) -> RunResult {
    let pool = Filter::any_digimon().max_level(6);
    let cands = ctx.all_digimons(pool.clone());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(t) = ctx.pick_digimon_prompt(pool, false, &SUSPEND_PICK)? else {
            return Ok(Outcome::Nothing);
        };
        let yours = effect_suspends_your_digimon(ctx, t.clone());
        Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: t }],
            move |ctx, applied| {
                if yours && applied.took_effect(0) {
                    return Ok(Outcome::reveal(
                        ctx.controller,
                        3,
                        RevealRemainder::DeckBottom,
                        move |ctx, batch| {
                            let revealed = ctx.revealed(&batch);
                            // ONE window: the [Shoto Kazama] add and the bird/[Vortex Warriors] add are
                            // roles over the same reveal — a Shoto itself carries [Vortex Warriors], and "two distinct
                            // cards" is the window's unconditional cross-role exclusion.
                            let shoto_offsets = revealed_offsets_where(&revealed, |r| {
                                r.matches_name(&query::NAME_EXACT_3)
                            });
                            let bird_offsets = revealed_offsets_where(&revealed, bird_or_vortex);
                            let sets = ctx.pick_roles_from_revealed_prompt(
                                &revealed,
                                vec![
                                    RevealRoleSpec {
                                        label: ADD_SHOTO_PICK.clone(),
                                        groups: vec![RevealGroup {
                                            label: GroupLabel::Text(GROUP_SHOTO_ADD.clone()),
                                            eligible: shoto_offsets,
                                            min: 1,
                                            max: 1,
                                        }],
                                    },
                                    RevealRoleSpec {
                                        label: ADD_BIRD_PICK.clone(),
                                        groups: vec![RevealGroup {
                                            label: GroupLabel::Text(GROUP_BIRD_VORTEX_ADD.clone()),
                                            eligible: bird_offsets,
                                            min: 1,
                                            max: 1,
                                        }],
                                    },
                                ],
                                &REVEAL_ROLES_WINDOW,
                            )?;
                            let mut to_hand_offsets: Vec<DeckOffset> =
                                sets.first().cloned().unwrap_or_default();
                            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
                            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                                batch,
                                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                                rest: RevealRemainder::DeckBottom,
                            }]))
                        },
                    ));
                }
                Ok(Outcome::Nothing)
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: gain 1 memory (Q5633: fires only for a
/// surviving winner — engine-enforced).
fn inherited_win_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-044",
    name: "ムーチョモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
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
                "[On Play] You may suspend 1 level 6 or lower Digimon. If this effect suspended your Digimon, reveal the top 3 cards of your deck. Add 1 [Shoto Kazama] and 1 card with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】Lv.6以下のデジモン1体をレストできる。この効果で自分のデジモンがレストしたなら、自分のデッキの上から3枚オープンする。その中の「風真照人」1枚と特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】可使1隻Lv.6以下的數碼寶貝休息。若我方數碼寶貝因此效果休息，從我方卡組最上面翻開3張卡片。將其中1張「風真照人」和1張含有「鳥」特徵或擁有「渦旋戰士」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】可以将1只等级不高于Lv.6的数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则翻开我方卡组最上方的3张卡牌。将其中1张“风真照人”和1张特征中包含“鸟”或拥有“旋风战士”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| suspend_then_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOTO: CardDef = CardDef {
        number: "T-SHOTO",
        name: "風真照人",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VORTEX_WARRIORS],
        ..CardDef::EMPTY
    };
    static BIRD: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GIANT_BIRD], // contains 「鳥」
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            bird_or_vortex(&crate::LiveCard::loose(&SHOTO)),
            "Shoto carries [Vortex Warriors]"
        );
        assert!(
            bird_or_vortex(&crate::LiveCard::loose(&BIRD)),
            "巨鳥型 contains 「鳥」"
        );
        assert!(!bird_or_vortex(&crate::LiveCard::loose(&FILLER)));
    }

    // Suspending YOUR OWN Digimon opens the reveal: 1 [Shoto Kazama] + 1 bird/[Vortex Warriors]
    // card go to the hand, the rest to the deck bottom.
    #[test]
    fn suspending_own_digimon_reveals_and_adds() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &BIRD, &FILLER, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MINE"], false));
        g.players[0].hand = vec!["BT24-044".into()];
        // Deck top → bottom: SHOTO, BIRD, FILLER (top = Vec tail).
        g.players[0].deck = vec!["T-FILL".into(), "T-BIRD".into(), "T-SHOTO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("host")
                            .suspended
                    );
                    e.answer_choice(greedy_role_answer(&roles))
                }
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "your Digimon was suspended"
        );
        assert!(c.players[0].hand.iter().any(|h| h == "T-SHOTO"));
        assert!(c.players[0].hand.iter().any(|h| h == "T-BIRD"));
        assert_eq!(
            c.players[0].deck,
            vec!["T-FILL".to_string()],
            "the rest returned to the deck bottom"
        );
    }

    // Suspending the OPPONENT's Digimon (Q5632 legal) does NOT open the reveal.
    #[test]
    fn suspending_opponent_digimon_skips_the_reveal() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &BIRD, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-044".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-BIRD".into(), "T-SHOTO".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChooseRevealedRoles { .. } => {
                    panic!("no reveal when the suspended Digimon is the opponent's")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "Q5632: the opponent's Digimon may be suspended"
        );
        assert_eq!(c.players[0].deck.len(), 3, "no reveal happened");
        assert!(c.players[0].hand.is_empty());
    }

    // Inherited [All Turns][OPT]: the carrier deletes an opponent Digimon in battle and survives
    // → +1 memory.
    #[test]
    fn inherited_battle_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-044", "T-MINE"], false));
        g.players[1].battle.push(inst(20, &["T-OPP"], true)); // suspended → a legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the DP-3000 defender was deleted in battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the winner survived"
        );
        assert_eq!(c.memory, 3, "the inherited box gained 1 memory");
    }
}
