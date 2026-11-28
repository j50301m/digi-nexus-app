//! BT7-030 AncientMegatheriummon（エンシェントメガテリウモン） — Blue Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Ancient Animal]/[Ten Warriors], Data.
//! Digivolve: Blue Lv.5: Cost 5.
//! Effect: [When Digivolving] For each card with [Hybrid] in its traits in this Digimon's
//!         digivolution cards, trash 1 digivolution card from the bottom of each of your opponent's
//!         Digimon. Then, for each Digimon your opponent has with no digivolution cards, ＜Draw 2＞.
//!         (Draw 2 cards from your deck.)
//!         [On Deletion] You may play 1 blue level 4 or lower card with [Hybrid] in its traits from
//!         your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-8-3-7, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_030::PLAY_GATE;

/// box 2 play filter: a blue Lv.4-or-lower card with the [Hybrid] trait.
fn blue_le4_hybrid_trait(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Blue)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt7_030::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // N = [Hybrid]-trait cards among my digivolution cards (under the top).
    let n = ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| crate::card_query::catalog::bt7_030::TRAIT_EXACT_1.matches(d))
            .count()
    });
    // Clause 1: trash N from the bottom of EACH opponent Digimon (skipped at N == 0).
    let count = u8::try_from(n).unwrap_or(u8::MAX);
    let ops: Vec<Op> = if count == 0 {
        Vec::new()
    } else {
        Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
            targets: ctx.all_digimons(Filter::opponent_digimon()),
            count: Declared::Fixed(count),
        })
        .into_ops()
    };
    if ops.is_empty() {
        // Nothing to trash: the "Then" clause still runs, on the board as it is.
        return draw_two_per_bare(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        draw_two_per_bare(ctx)
    }))
}

/// Clause 2 ("Then, for each Digimon your opponent has with no digivolution cards, ＜Draw 2＞"):
/// counted on the board as it stands when this step resolves.
fn draw_two_per_bare(ctx: &Ctx) -> RunResult {
    let bare = ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .len();
    let n = u8::try_from(bare.saturating_mul(2)).unwrap_or(u8::MAX);
    Ok(if n > 0 {
        Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT7-030",
    name: "エンシェントメガテリウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_ANIMAL,
        crate::TypeTrait::TEN_WARRIORS,
    ],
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
                "[When Digivolving] For each card with [Hybrid] in its traits in this Digimon's digivolution cards, trash 1 digivolution card from the bottom of each of your opponent's Digimon. Then, for each Digimon your opponent has with no digivolution cards, ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【進化時】このデジモンの進化元の、特徴に「ハイブリッド体」を持つカード1枚ごとに、相手のデジモン全ての進化元を下から1枚破棄する。その後、進化元を持たない相手のデジモン1体ごとに、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【進化時】此數碼寶貝的進化元中，每有1張擁有「混合體」特徵的卡片，從下面廢除對方全數數碼寶貝的進化元1張。之後，對方每有1隻未持有進化元的數碼寶貝，《2抽》（從我方的卡組中抽取2張卡片）。",
                "【进化时】此数码宝贝的进化源中每存在1张拥有“混合体”特征的卡牌，丢弃对方所有数码宝贝最下方的1张进化源。此后，对方场上每存在1只没有进化源的数码宝贝，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 blue level 4 or lower card with [Hybrid] in its traits from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ青のLv.4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵的藍色Lv.4以下卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的蓝色卡牌。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand],
                        blue_le4_hybrid_trait,
                        &PLAY_GATE,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "マグナガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue Lv.4 [Hybrid]-trait card in hand for the [On Deletion] play.
    static HAND_HYB: CardDef = CardDef {
        number: "T-HHYB",
        name: "ヴリトラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // box 1: digivolve into AncientMegatheriummon with TWO [Hybrid] under-cards (N=2). Two opponent
    // Digimon: one with 1 digivolution card (→ trashed to 0, draw eligible), one with 3 (→ 1 left).
    // Draw 2 for the one left empty.
    #[test]
    fn trashes_per_hybrid_then_draws_for_emptied_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HYBRID, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Source stack bottom→top: HYBRID, HYBRID, SRC5 (top) → 2 [Hybrid] digivolution cards (N=2).
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB", "T-HYB", "T-SRC5"], false));
        g.players[0].hand = vec!["BT7-030".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5]; // §8-1-3 draw + 2 draw-2
        // Opp A: 1 digivolution card → trashed to 0 (draw-eligible). Opp B: 3 digivolution cards → 1 left.
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FOE"], false)); // 1 digi-card
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL", "T-FILL", "T-FOE"], false)); // 3 digi-cards
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Opp A: trashed its single digivolution card → top only.
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            1
        );
        // Opp B: trashed 2 of its 3 digivolution cards → top + 1 = 2.
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .stack()
                .len(),
            2
        );
        // §8-1-3 digivolve draw (1) + draw 2 for the ONE emptied opponent = 3.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 3,
            "digivolve draw + draw 2"
        );
    }

    // One opponent Digimon's trash is BLOCKED (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so with N=2 it keeps its single digivolution card;
    // the other (1 card, unshielded) is bared. The continuation counts the real board: ONE bare
    // opponent ⇒ draw 2, not 4. (A guess that both "reach 0" would have drawn 4.)
    #[test]
    fn blocked_trash_does_not_count_toward_the_draw() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HYBRID, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB", "T-HYB", "T-SRC5"], false)); // N=2
        g.players[0].hand = vec!["BT7-030".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
        let mut shielded = inst(10, &["T-FILL", "T-FOE"], false); // 1 digi-card, shielded
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FOE"], false)); // 1 digi-card → bared
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            2,
            "the shielded one kept its digivolution card"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .stack()
                .len(),
            1,
            "the unshielded one was bared"
        );
        // §8-1-3 digivolve draw (1) + draw 2 for the ONE really-bare opponent = 3 (not 5).
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 3,
            "digivolve draw + draw 2 for the single bare opponent"
        );
    }

    // box 1, N=0 ("Then" still runs): no [Hybrid] under-cards → no trashing, but an opponent Digimon
    // ALREADY with no digivolution cards still draws 2.
    #[test]
    fn draws_for_already_empty_opponent_even_with_no_hybrid() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // no [Hybrid] under-card → N=0
        g.players[0].hand = vec!["BT7-030".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // already 0 digivolution cards
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // §8-1-3 draw (1) + draw 2 for the already-empty opponent = 3.
        assert_eq!(e.committed().players[0].deck.len(), deck_before - 3);
    }

    // box 2 [On Deletion]: opt in, play a blue Lv.4 [Hybrid]-trait card from hand for free.
    #[test]
    fn on_deletion_plays_hybrid_from_hand() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HAND_HYB, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC5", "BT7-030"], true)); // suspended → attackable
        g.players[0].hand = vec!["T-HHYB".into()];
        g.players[1].battle.push(inst(20, &["T-KILL"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let r = e.answer_choice(Answer::Indices(vec![0])); // opt in
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Indices(vec![0]))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HHYB")),
            "the blue Lv.4 [Hybrid] was played for free"
        );
    }
}
