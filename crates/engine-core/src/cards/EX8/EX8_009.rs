//! EX8-009 Guilmon (X Antibody)（ギルモンX抗体） — Digimon / Red·Purple / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Dark Dragon]/[X Antibody].
//! Digivolve: Red/Purple Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] [Gigimon]/[Guilmon]: Cost 0
//!        (two bare-bracket exact-name lines — one per name).
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Growlmon] or
//!     [Gallantmon] in its name and 1 [X Antibody] among them to the hand. Return the rest to the
//!     bottom of the deck.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 1 memory.
//! [Security] (none)
//!
//! References: Q1841, Q3829, Q3874, §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::ex8_009 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_009::GROUP_GROWLMON_OR_GALLANTMON_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_009::GROUP_X_ANTIBODY;

use crate::decision::prompt::catalog::ex8_009::REVEAL_ADD;

/// A card with [Growlmon] OR [Gallantmon] in its name (§A7 alias-aware substring, either name).
fn growlmon_or_gallantmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_GROWLMON)
        || d.matches_name(&query::NAME_CONTAINS_GALLANTMON)
}

/// A card whose NAME is exactly [X Antibody] (§2-3-1-2 bare bracket, alias-aware via `name_is`;
/// Q1841 — the [X-Antibody] TRAIT does NOT count).
fn x_antibody(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_X_ANTIBODY)
}

/// `[On Play]`/`[When Digivolving]`: reveal 3, force-add a [Growlmon]/[Gallantmon]-name card + an
/// [X Antibody] card, rest → deck bottom.
fn reveal_add(ctx: &Ctx) -> RunResult {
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
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                let n = eligible.len().min(1) as u8; // "add as many as possible" → forced ≤1 each
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // A single card can satisfy BOTH criteria (a [Growlmon]/[Gallantmon] carrying [X Antibody]); the
            // pick machinery assumes DISJOINT groups, so drop a shared index from the name group (prefer the
            // stricter [X Antibody] group).
            let mut a = group(growlmon_or_gallantmon, &GROUP_GROWLMON_OR_GALLANTMON_NAME);
            let b = group(x_antibody, &GROUP_X_ANTIBODY);
            a.eligible.retain(|i| !b.eligible.contains(i));
            a.min = a.eligible.len().min(1) as u8;
            a.max = a.min;
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, vec![a, b], &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[Your Turn][Once Per Turn]` `When::OnAnyDeletion`: an OPPONENT field Digimon deleted on
/// your turn → gain 1 memory (Q3874).
fn inherited_gain_on_opp_deletion(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && ctx.game.turn() == ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-009",
    name: "ギルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Red/Purple Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gigimon]/[Guilmon]: Cost 0 — two bare-bracket
        // exact-name lines, one per name.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ギギモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("ギルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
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
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Growlmon] or [Gallantmon] in its name and 1 [X Antibody] among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「グラウモン」/「デュークモン」を含むカード1枚と「X抗体」1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「古拉獸」/「紅蓮騎士獸」的卡片和1張「X抗體」加入手牌。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“古拉兽”/“公爵兽”的卡牌和1张“X抗体”加入手牌。剩余的卡牌放回到卡组最下方。",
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
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_gain_on_opp_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GROWLMON_X: CardDef = CardDef {
        number: "T-GRX",
        name: "グラウモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static GALLANTMON: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    /// The card the bare bracket names (BT9-109's shape): NAMED "X Antibody", no [X-Antibody] trait.
    static XPLUGIN: CardDef = CardDef {
        number: "T-XP",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    /// Its mirror: the [X-Antibody] TRAIT under a name that is neither [X Antibody] nor
    /// [Growlmon]/[Gallantmon] — Q1841 says this is NOT a candidate for either group.
    static XTRAIT: CardDef = CardDef {
        number: "T-XT",
        name: "Xetamon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GUILMON: CardDef = CardDef {
        number: "T-GUI",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OTHER2: CardDef = CardDef {
        number: "T-O2",
        name: "Othertwo",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 top so Guilmon-X's INHERITED [Your Turn] reactor is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: reveal a [Growlmon]-name card + an [X Antibody] Option + a vanilla → adds the first two.
    #[test]
    fn on_play_adds_name_card_and_x_antibody() {
        // Register GALLANTMON (T-GAL): the deck's top card, a name-only ([Gallantmon]) card carrying
        // NO [X Antibody] trait, so group A (name) and group B (X Antibody) stay disjoint.
        let reg = Registry::new(vec![&CARD, &GROWLMON_X, &GALLANTMON, &XPLUGIN, &VANILLA]);
        let mut g = base_game();
        // Deck top→down: vanilla (offset2), XPLUGIN (offset1), Growlmon-X (offset0, very top).
        // NOTE Growlmon-X carries BOTH criteria; it is preferred for the [X Antibody] group, so the
        // name group falls to a different card — here only XPLUGIN also carries [X Antibody]. To keep
        // the two groups distinct, put a name-only card at the top.
        g.players[0].deck = vec!["T-VAN".into(), "T-XP".into(), "T-GAL".into()];
        // Group A (name) → T-GAL at offset 0; Group B (X Antibody) → T-XP at offset 1.
        let answers = [Answer::Indices(vec![0, 1])];
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand.len() == 2 && hand.contains(&top[0]) && hand.contains(&top[1]),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Box coverage: the same body as effect[0] `[On Play]`, driven through `Engine` — the
    // sibling above builds a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn on_play_through_engine_adds_both_cards() {
        let reg = Registry::new(vec![&CARD, &GROWLMON_X, &GALLANTMON, &XPLUGIN, &VANILLA]);
        let mut g = base_game();
        g.memory = 6; // play cost 3 → 3 left, so the turn does not pass mid-effect
        g.players[0].hand = vec!["EX8-009".into()];
        // Deck bottom→top: vanilla, XPLUGIN (offset 1), Gallantmon (offset 0 = the very top).
        g.players[0].deck = vec!["T-VAN".into(), "T-XP".into(), "T-GAL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])], // name group → T-GAL, [X Antibody] group → T-XP
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GAL".to_string())
                && c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-XP".to_string()),
            "both forced adds reached the hand: {:?}",
            c.players[0].hand
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the unpicked card went to the BOTTOM of the deck"
        );
    }

    /// Group B reads the NAME (§2-3-1-2), not the [X-Antibody] TRAIT (Q1841). The reveal
    /// holds a name-only [Gallantmon] and a TRAIT-only X card, so exactly ONE card is added. Under
    /// the old trait read the forced group B also fills and `T-XT` reaches the hand — the hand/deck
    /// assertions are engine-observable, so a revert fails on behaviour rather than on wording.
    #[test]
    fn x_antibody_group_reads_the_name_not_the_trait() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &XTRAIT, &VANILLA]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].hand = vec!["EX8-009".into()];
        // Deck bottom→top: vanilla, XTRAIT (offset 1), Gallantmon (offset 0 = the very top).
        g.players[0].deck = vec!["T-VAN".into(), "T-XT".into(), "T-GAL".into()];
        let mut e = Engine::new(g, &reg);
        // Answered GREEDILY rather than from a fixed script: under a revert the [X Antibody] group
        // becomes fillable, and a fixed script would die on "pause not in the script" instead of on
        // the behaviour. A greedy answer resolves either way, so the red lands on the assertion.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let mut picked: Vec<usize> = Vec::new();
                    for g in &groups {
                        let take: Vec<usize> = g
                            .eligible
                            .iter()
                            .copied()
                            .filter(|i| !picked.contains(i))
                            .take(g.max as usize)
                            .collect();
                        picked.extend(take);
                    }
                    e.answer_choice(Answer::Indices(picked))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XT".to_string()),
            "the [X-Antibody] TRAIT alone is not a card named [X Antibody] (Q1841)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GAL".to_string()),
            "the name group still fills — the window ran"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the two unpicked cards went to the BOTTOM of the deck"
        );
    }

    // Digivolving from Guilmon (a matching name) costs 0 memory (the special line).
    #[test]
    fn digivolve_from_guilmon_free() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &OTHER2]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-GUI"])); // Red Lv.2 Guilmon
        g.players[0].battle.push(inst(2, &["T-O2"])); // non-Guilmon Lv.2
        g.players[0].hand = vec!["EX8-009".into()];
        g.players[0].deck = vec!["T-O2".into(), "T-O2".into(), "T-O2".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30, "resume loop did not converge");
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // cheapest = free name line
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![])), // add nothing
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            mem_before,
            "Guilmon special line = cost 0"
        );
    }

    // Inherited [Your Turn]: an OPPONENT Digimon deleted in battle on your turn → +1 memory.
    // Drives the real engine: your under-carried Guilmon-X attacks and deletes a weaker suspended
    // opponent Digimon; the inherited reactor gains 1 memory. Revert effect[2] → no gain.
    #[test]
    fn inherited_gains_memory_on_opp_deletion() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = base_game();
        g.turn = 0; // your turn
        g.players[0].battle = vec![inst(1, &["EX8-009", "T-TOP"])]; // Guilmon-X under a Lv.4 6000 top
        g.players[1].battle = vec![inst(10, &["T-FOE"])]; // 1000-DP foe
        g.players[1].battle[0].suspended = true; // suspended ⇒ a legal §11-2-7 target
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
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
            assert!(guard < 30, "resume loop did not converge");
            r = e.answer_choice(Answer::Bool(true));
        }
        // The 6000 top beat the 1000 foe → foe deleted → inherited reactor gains 1 memory.
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted in battle"
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before + 1,
            "inherited [Your Turn] gains 1 memory when an opponent Digimon is deleted"
        );
    }

    // REVERT-PROOF: on the OPPONENT's turn the inherited [Your Turn] reactor must NOT fire.
    #[test]
    fn no_gain_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn — the inherited effect is [Your Turn], so it must not fire
        g.memory = -3; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle = vec![inst(1, &["EX8-009", "T-TOP"])];
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        g.players[0].battle[0].suspended = true; // p1's attacker can hit our suspended top
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // p1 attacks our (suspended) 6000 top with the 1000 foe; the foe loses and is deleted.
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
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
            assert!(guard < 30, "resume loop did not converge");
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before,
            "the inherited [Your Turn] reactor does not fire on the opponent's turn"
        );
    }

    // The negative, driven so the attack is provably legal (memory on the CURRENT turn holder's
    // side, §16-16) and the deletion really happens: the 1000 DP foe loses the §14 battle against
    // our suspended 6000 DP top — an opponent Digimon IS deleted, yet the inherited [Your Turn]
    // reactor still must not fire on the opponent's turn.
    #[test]
    fn no_gain_on_opponent_turn_with_a_real_deletion() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn — the inherited effect is [Your Turn], so it must not fire
        g.memory = -3; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g.players[0].battle = vec![inst(1, &["EX8-009", "T-TOP"])];
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        g.players[0].battle[0].suspended = true; // p1's attacker can hit our suspended top
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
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
            assert!(guard < 30, "resume loop did not converge");
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the battle really happened: the 1000 DP foe was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before,
            "the inherited [Your Turn] reactor does not fire on the opponent's turn"
        );
    }
}
