//! EX2-007 Mother D-Reaper（マザー デ・リーパー） — Digi-Egg / White / Level none / DP 15000 / no cost.
//! Traits: [D-Reaper] / [Ability Synthesis Agent].
//! Digivolve: (none — a level-less Digi-Egg can't be digivolved from, Q3275).
//! [Effect]
//!   [All Turns] This Digimon can't attack and isn't affected by your opponent's effects.
//!   [Main][Once Per Turn] If you don't have another [Mother D-Reaper] in play, place 1 of your
//!     [ADR-02 Searcher]s from in play or from your hand under this Digimon as its bottom
//!     digivolution card.
//!   [Your Turn][Once Per Turn] When you would play a card with [D-Reaper] in its traits from your
//!     hand, you may reduce its play cost by 1 for each of this Digimon's digivolution cards.
//! [Inherited] (none) · [Security] (none)
//!
//! Q&A references: Q3273, Q3274, Q3276, Q3277, Q3280, Q3285, Q3286, Q3279, Q3281, Q3282, Q3287.

use crate::card_query::catalog::ex2_007 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_007::MAIN_PLACE_PROMPT;
use crate::decision::prompt::catalog::ex2_007::REDUCE_GATE_PROMPT;

fn is_dreaper_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex2_007::TRAIT_EXACT_1.matches(&d)
}

/// The controller's battle-area instances (excluding `except`) whose top card is named
/// "Mother D-Reaper" — used for the "another [Mother D-Reaper] in play" self-exclusion.
fn other_mother_in_play(ctx: &Ctx, except: Iid) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        i.iid() != except
            && top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
    })
}

// [Main][OPT]: place 1 [ADR-02 Searcher] from play or hand under this Digimon (bottom).
fn main_place_searcher(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you don't have ANOTHER [Mother D-Reaper] in play" (self-exclusion).
    if other_mother_in_play(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    // Combined candidate list: field [ADR-02 Searcher] instances first, then hand copies.
    let field_srcs: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_2))
        .collect();
    let hand_idxs: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_2.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    // One card id per candidate (all "ADR-02 Searcher"), field then hand, index-aligned to `pick`.
    let mut opts: Vec<PickFace> = Vec::new();
    for source in &field_srcs {
        opts.push(PickFace::FieldTop(source.clone()));
    }
    for &i in &hand_idxs {
        if let Some(c) = ctx.game.own_hand().get(i) {
            opts.push(PickFace::Card(c.clone()));
        }
    }
    if opts.is_empty() {
        return Ok(Outcome::Nothing); // nothing to place
    }
    // Mandatory placement (the player already chose to activate the [Main]); labeled source pick.
    let Some(&pos) = ctx
        .pick_from_faces_prompt(&opts, 1, 1, &MAIN_PLACE_PROMPT)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let op = if let Some(source) = field_srcs.get(pos) {
        // Q3287: a FIELD [ADR-02 Searcher] — only its top card is placed, its own under-cards trash.
        Op::PlaceUnderAsDigivolution {
            source: source.clone(),
            host: me,
        }
    } else {
        let hi = pos.saturating_sub(field_srcs.len());
        match hand_idxs.get(hi) {
            Some(&hand_index) => Op::PlaceHandCardUnderAsDigivolution {
                host: me,
                hand_index,
                bottom: true,
            },
            None => return Ok(Outcome::Nothing),
        }
    };
    Ok(Outcome::Sequence(vec![op]))
}

// [Your Turn][OPT] When you would play a [D-Reaper]-trait card from hand: reduce its cost by the
// count of this Digimon's digivolution cards.
fn would_play_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller
        || !own_play_matches(ctx, Some(PlayedFrom::Hand), is_dreaper_trait)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let n = digivolution_card_count(ctx.game, me) as i32;
    if n <= 0 {
        return Ok(Outcome::Nothing); // no digivolution cards → nothing to reduce (no OPT spent)
    }
    if !ctx.activation_gate(&REDUCE_GATE_PROMPT)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(n)))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-007",
    name: "マザー デ・リーパー",
    card_type: CardType::DigiEgg,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(15000),
    traits: &[crate::TypeTrait::ABILITY_SYNTHESIS_AGENT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】［ターンに1回］",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] If you don't have another [Mother D-Reaper] in play, place 1 of your [ADR-02 Searcher]s from in play or from your hand under this Digimon as its bottom digivolution card.",
                "【メイン】［ターンに1回］他の自分の「マザー デ・リーパー」がいないとき、自分の「ADR-02=サーチャー」1体か手札の「ADR-02=サーチャー」1枚を、このデジモンの進化元の1番下に置く。",
                "【主要】［每回合1次］場上沒有我方其他的「母型數碼死神」時，將1隻我方的「ADR-02=搜索者」或1張手牌中的「ADR-02=搜索者」放置在此數碼寶貝的進化元最下面。",
                "【主要】[每回合1次]当我方的场上没有其它“母型数码死神”存在时，将我方的1只“ADR-02=搜索者”或手牌中的1张“ADR-02=搜索者”置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you would play a card with [D-Reaper] in its traits from your hand, you may reduce its play cost by 1 for each of this Digimon's digivolution cards.",
                "【自分のターン】［ターンに1回］手札の特徴に「デ・リーパー」を持つカードを登場させるとき、支払う登場コストをこのデジモンの進化元1枚ごとに-1できる。",
                "【我方回合】［每回合1次］使手牌中擁有「數碼死神」特徵的卡片登場時，此數碼寶貝每有1張進化元所耗費的登場消耗值即可-1。",
                "【我方的回合】[每回合1次]当从手牌中登场拥有“数码死神”特征的卡牌时，此数码宝贝每有1张进化源可以使需支付的登场费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_place_searcher(ctx),
            },
        ),
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_play_reduce(ctx),
            },
        ),
    ],
    // [All Turns] can't attack + isn't affected by opponent's effects — a static self grant.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Restrict(Restriction::Attack),
                Modifier::Immune(Immunity::OpponentAllEffects),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ADR02: CardDef = CardDef {
        number: "ADR-02=サーチャー",
        name: "ADR-02=サーチャー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::INTEL_ACQUISITION_AGENT],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static NORMAL: CardDef = CardDef {
        number: "T-NORM",
        name: "Normalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A tiny [Main] helper that emits Op::MoveBreedingToBattle for p0 (drives mech1 via public API).
    static MOVER: CardDef = CardDef {
        number: "T-MOVE",
        name: "Movermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle { player: 0 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // A tiny [Main] helper that bounces two fixed iids (1, 2) — drives mech2 + control case.
    static BOUNCER: CardDef = CardDef {
        number: "T-BOUNCE",
        name: "Bouncermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // mech1 (Q3276): a level-less Mother D-Reaper with DP in the breeding area MOVES to the battle area.
    #[test]
    fn mech1_breeding_move_promotes_level_less_digiegg() {
        let reg = Registry::new(vec![&CARD, &MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].breeding.push(inst(1, &["EX2-007"])); // Mother D-Reaper in breeding
        g.players[0].battle.push(inst(2, &["T-MOVE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Mother D-Reaper (level-less, has DP) moved breeding → battle (Q3276)"
        );
        assert!(
            c.players[0].breeding.iter().all(|i| i.iid != 1),
            "no longer in breeding"
        );
    }

    // mech2 (Q3281): a battle-area Mother D-Reaper that would be returned to hand goes FACE DOWN to
    // the BOTTOM of the egg deck; a normal Digimon still bounces to hand (control).
    #[test]
    fn mech2_digiegg_bounce_redirects_to_egg_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &NORMAL, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-007"])); // Mother D-Reaper (DigiEgg) in battle
        g.players[0].battle.push(inst(2, &["T-NORM"])); // a normal Digimon (control)
        g.players[0].battle.push(inst(3, &["T-BOUNCE"]));
        g.players[0].egg_deck = vec!["OLD-EGG".into()]; // an existing egg (index 0 = current bottom)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // Mother D-Reaper → NOT in hand; instead at the BOTTOM (index 0) of the egg deck.
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX2-007".to_string()),
            "the Digi-Egg did NOT go to hand"
        );
        assert_eq!(
            c.players[0].egg_deck.first().map(|card| card.as_str()),
            Some("EX2-007"),
            "the Digi-Egg landed FACE DOWN at the BOTTOM of the egg deck (Q3281)"
        );
        // Control: the normal Digimon bounced to hand as usual.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-NORM".to_string()),
            "a normal (non-egg) Digimon still bounces to hand"
        );
    }

    // A plain [D-Reaper]-trait Digimon (no effects) — the [Your Turn] cost-reduce subject.
    static DREAPER: CardDef = CardDef {
        number: "T-DR",
        name: "Dreapermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };

    // [Main][OPT]: place a FIELD [ADR-02 Searcher] under Mother D-Reaper as its BOTTOM digivolution
    // card (the searcher leaves its own zone; only its top card survives — Q3287).
    #[test]
    fn main_places_field_searcher_at_bottom() {
        let reg = Registry::new(vec![&CARD, &ADR02]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-007"])); // Mother D-Reaper (host)
        g.players[0].battle.push(inst(2, &["ADR-02=サーチャー"])); // a field ADR-02 (the source)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only source
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The ADR-02 instance left the battle area.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the source ADR-02 left its zone"
        );
        // It now sits at the BOTTOM (index 0) of Mother's stack, under the egg top.
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mother");
        assert_eq!(
            mother.stack_bottom().map(String::as_str),
            Some("ADR-02=サーチャー"),
            "ADR-02 placed as the bottom digivolution card"
        );
        assert_eq!(
            mother.stack_top().map(String::as_str),
            Some("EX2-007"),
            "the egg stays on top"
        );
    }

    // [Main] self-exclusion: with ANOTHER [Mother D-Reaper] in play, the effect does nothing — the
    // ADR-02 stays in its own zone and Mother gains no digivolution card.
    #[test]
    fn main_does_nothing_with_second_mother() {
        let reg = Registry::new(vec![&CARD, &ADR02]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-007"])); // activating Mother
        g.players[0].battle.push(inst(2, &["ADR-02=サーチャー"])); // a field ADR-02
        g.players[0].battle.push(inst(3, &["EX2-007"])); // a SECOND Mother in play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            // Answer any placement pick too: if self-exclusion were broken the effect would prompt a
            // source pick, and answering it would MOVE the ADR-02 → the assertions below would fail.
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "ADR-02 still in play (self-exclusion: another Mother present)"
        );
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mother");
        assert_eq!(
            mother.stack(),
            vec!["EX2-007".to_string()],
            "no card placed under Mother"
        );
    }

    // [Your Turn][OPT] would_play_reduce: Mother with N=2 digivolution cards reduces a [D-Reaper]
    // hand card's play cost by 2 when accepted (cost 5 → net 3 spent from memory).
    #[test]
    fn would_play_reduces_dreaper_cost_by_digivolution_count() {
        let reg = Registry::new(vec![&CARD, &ADR02, &DREAPER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // Mother with 2 digivolution cards under it (stack = [under, under, egg-top]).
        g.players[0].battle.push(inst(
            1,
            &["ADR-02=サーチャー", "ADR-02=サーチャー", "EX2-007"],
        ));
        g.players[0].hand = vec!["T-DR".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the reduction
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // cost 5 − 2 (two digivolution cards) = 3 spent from memory.
        assert_eq!(
            e.committed().memory,
            before - 3,
            "cost 5 reduced by 2 → net 3"
        );
    }

    // Control: declining the reduce gate pays the full cost (5).
    #[test]
    fn would_play_full_cost_when_declined() {
        let reg = Registry::new(vec![&CARD, &ADR02, &DREAPER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(
            1,
            &["ADR-02=サーチャー", "ADR-02=サーチャー", "EX2-007"],
        ));
        g.players[0].hand = vec!["T-DR".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, before - 5, "declined → full cost 5");
    }

    // persistent: can't attack + immune to opponent effects (static self grant).
    #[test]
    fn static_restrict_and_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["EX2-007"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "isn't affected by opponent's effects"
        );
    }

    // §4-17-2: having DP, not a level or a Digi-Egg category, permits moving.
    #[test]
    fn mech1_level_less_digimon_with_dp_can_move() {
        let reg = Registry::new(vec![&ADR02, &MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // ADR-02 Searcher: CardType::Digimon, level None, dp Some — the exact "level-less Digimon".
        g.players[0].breeding.push(inst(1, &["ADR-02=サーチャー"]));
        g.players[0].battle.push(inst(2, &["T-MOVE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].breeding.iter().all(|i| i.iid != 1),
            "a level-less Digimon with DP can move"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "moved to battle"
        );
    }

    // A [Main] helper that sends a fixed iid to security via Op::FieldToSecurity (drives mech2's
    // FieldToSecurity redirect branch).
    static SEC_MOVER: CardDef = CardDef {
        number: "T-SECMV",
        name: "SecMovermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::FieldToSecurity {
                            iid: ctx.game.test_reference(1),
                            top: true,
                            face_up: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // mech2 (Q3281, FieldToSecurity path): a battle-area Mother D-Reaper that would be moved to the
    // SECURITY stack instead goes to the egg-deck bottom (a Digi-Egg can't sit in security). Bites a
    // revert of the DigiEgg branch in the `Op::FieldToSecurity` arm.
    #[test]
    fn mech2_field_to_security_digiegg_redirects_to_egg_deck() {
        let reg = Registry::new(vec![&CARD, &SEC_MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-007"])); // Mother D-Reaper on the field
        g.players[0].battle.push(inst(2, &["T-SECMV"]));
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].egg_deck.first().map(|card| card.as_str()),
            Some("EX2-007"),
            "Mother D-Reaper landed face-down at the egg-deck bottom, not in security"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec,
            "security stack unchanged (the Digi-Egg never entered security)"
        );
    }

    // filter regression: a level-LESS Digimon is outside the level continuum, so a `max_level(N)`
    // filter must NOT select it. Bites a revert of the `filter.rs` `unwrap_or(0)` → `is_some_and`
    // change (which would treat a level-less Digimon as level 0 and wrongly include it).
    #[test]
    fn filter_max_level_excludes_level_less_digimon() {
        let reg = Registry::new(vec![&ADR02, &NORMAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[1].battle.push(inst(1, &["ADR-02=サーチャー"])); // opponent, level None
        g.players[1].battle.push(inst(2, &["T-NORM"])); // opponent, level 4
        let legal = crate::FilterData::opponent_digimon()
            .max_level(4)
            .legal(&g, &reg, 0);
        assert!(
            !legal.contains(&1),
            "a level-less Digimon is not a 'level 4 or lower' target"
        );
        assert!(legal.contains(&2), "the level-4 Digimon IS a legal target");
    }
}
