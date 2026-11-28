//! BT7-013 MetalGreymon（メタルグレイモン） — Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [On Play] If you have a Tamer in play, gain 2 memory. If you don't have a Tamer in play,
//!         you may play 1 red Tamer card from your hand without paying its memory cost.
//! Inherited: [Your Turn][Once Per Turn] When one of your opponent's Digimon is deleted, gain 1
//!            memory.
//! Security: (none)
//!
//! - effect[0] `[On Play]`: the two branches are MUTUALLY EXCLUSIVE (Q1514) — decided ONCE by the
//!   board state at activation. If a Tamer is already in play ⇒ gain 2 memory. Otherwise ⇒ an
//!   optional labeled "you may play 1 red Tamer from hand for free"; even if that play then puts a
//!   Tamer in play, you do NOT also gain 2 (the branch was chosen before the play).
//! - effect[1] inherited `[Your Turn][Once Per Turn]` (`When::OnAnyDeletion`): when an OPPONENT's
//!   Digimon is deleted on your turn (any cause), gain 1 memory. Q1515: even if a single effect
//!   deletes 2+ Digimon, you gain only 1 — the trigger fires once per deletion EVENT and the
//!   `[Once Per Turn]` caps repeats.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_013::PLAY_GATE;

/// "a red Tamer card" — the [On Play] play-from-hand filter.
fn red_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Red)
}

/// Whether `player` has any battle-area Tamer (any colour) in play.
fn has_tamer<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player)
        .any(|i| top_card_def(game, registry, i.iid()).is_some_and(|d| d.is_tamer()))
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    // Q1514: decide the branch from the board state NOW, before any play.
    if has_tamer(ctx.game, ctx.registry, ctx.controller) {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    } else {
        // No Tamer ⇒ ONLY the "you may play 1 red Tamer for free" branch (never the +2 memory).
        play_one_card_from_zones_gated(ctx, &[Zone::Hand], red_tamer, &PLAY_GATE)
    }
}

fn inherited_on_opponent_deletion(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-013",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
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
                "[Your Turn][Once Per Turn] When one of your opponent's Digimon is deleted, gain 1 memory.",
                "【自分のターン】［ターンに1回］相手のデジモンが消滅したとき、メモリーを+1する。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，内存值+1。",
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
                "[On Play] If you have a Tamer in play, gain 2 memory. If you don't have a Tamer in play, you may play 1 red Tamer card from your hand without paying its memory cost.",
                "【登場時】自分のテイマーがいるとき、メモリーを+2する。自分のテイマーがいないとき、自分の手札から、赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】場上存在我方馴獸師時，記憶體+2。場上不存在我方馴獸師時，從我方手牌中，1張紅色馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】当我方的场上存在驯兽师时，内存值+2。当我方的场上没有驯兽师时，可以从我方的手牌中，不支付费用登场1张红色驯兽师卡牌。",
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
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opponent_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option whose [Main] deletes 1 opponent Digimon (to fire the inherited [Your Turn] gain).
    fn kill(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        let iid = ctx
            .game
            .battle(opp)
            .next()
            .map(|i| i.iid())
            .unwrap_or(ctx.game.test_reference(0));
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid,
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with a Tamer already in play ⇒ gain 2 memory (no Tamer-play branch).
    #[test]
    fn on_play_with_tamer_gains_2() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-RTMR"])); // a Tamer already in play
        g.players[0].hand = vec!["BT7-013".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // played cost 7, then +2 from the effect → net memory −7 + 2 = −5.
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            -5,
            "gained 2 memory (cost 7, +2)"
        );
    }

    // [On Play] with NO Tamer ⇒ may play a red Tamer for free; Q1514: NOT also +2 memory afterwards.
    #[test]
    fn on_play_without_tamer_plays_red_tamer_not_plus2() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-013".into(), "T-RTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Tamer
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RTMR")),
            "red Tamer played from hand for free"
        );
        // Q1514: ONLY the MetalGreymon play cost (7) was paid; the Tamer play was free and gave NO +2.
        assert_eq!(
            crate::memory_from(c, 0),
            -7,
            "Q1514: no +2 memory after playing the Tamer"
        );
    }

    // Inherited [Your Turn]: p0 deletes p1's Digimon (over MetalGreymon's owner side) ⇒ gain 1 memory.
    #[test]
    fn inherited_gains_1_on_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &UNDER, &FOE, &KILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn (the inherited box is [Your Turn] for p0)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // p0's Digimon carries MetalGreymon as a digivolution card; p0 holds a killer Option.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-013", "T-UNDER"]));
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // the opponent Digimon to delete
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "inherited box gained 1 memory"
        );
    }
}
