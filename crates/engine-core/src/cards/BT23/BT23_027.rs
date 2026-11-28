//! BT23-027 Angemon（エンジェモン） — Digimon / Yellow·Blue / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Angel]/[Hudie]/[CS].
//! Digivolve: Yellow/Black Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Patamon]/Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] ＜Draw 1＞. Then, if it's your turn, 2 of your Digimon may DNA
//!     digivolve into [Shakkoumon] in the hand.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card,
//!     it isn't deleted.)
//! [Security] (none)
//! Q&A: Q5256/Q5257 (unanswered) — general principles: a copy played BY AN EFFECT on your turn still
//!   fires this `[On Play]`, and the freshly-played card itself may be one of the 2 DNA sources (it
//!   is on the field when the trigger resolves).

use crate::card_query::catalog::bt23_027 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_027::DNA_SET_PROMPT;

/// A [Shakkoumon] Digimon card that carries a `[DNA Digivolve]` requirement (alias-aware).
fn is_dna_shakkoumon<'registry>(registry: impl RegistryRead<'registry>, c: &CardId) -> bool {
    let registry = registry.read_registry();

    registry.get(c).is_some_and(|d| {
        d.printed_card_type() == CardType::Digimon
            && query::NAME_EXACT_SHAKKOUMON.matches(&d)
            && !d.dna().is_empty()
    })
}

/// `[On Play]/[When Digivolving]`: ＜Draw 1＞; then, on your turn, 2 of your Digimon may DNA
/// digivolve into a hand [Shakkoumon].
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            if ctx.game.turn() != p {
                return Ok(Outcome::Nothing); // "if it's your turn" — the DNA half is turn-gated
            }
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| is_dna_shakkoumon(ctx.registry, c))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let pool: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
            if cands.is_empty() || pool.len() < 2 {
                return Ok(Outcome::Nothing);
            }
            // `Op::DnaDigivolve` re-validates the DnaReq against the pair at apply time.
            let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: cands,
                },
                DnaSourceSlots::optional_pool(pool),
                None,
                &DNA_SET_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }]))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT23-027",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Patamon]/Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            name_exact: Some("パタモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANGEL,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] ＜Draw 1＞. Then, if it's your turn, 2 of your Digimon may DNA digivolve into [Shakkoumon] in the hand.",
            "【登場時】【進化時】≪1ドロー≫。その後、自分のターンなら、自分のデジモン2体で手札の「シャッコウモン」にジョグレス進化できる。",
            "【登場時】【進化時】《1抽》。之後，若是我方回合，可將我方2隻數碼寶貝合體進化成手牌中的「古神獸」。",
            "【登场时】【进化时】《抽1张卡》。此后，若在我方的回合中，则可以将我方2只数码宝贝合步进化成手牌中的“土偶兽”。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Shakkoumon]-named DNA target: Yellow Lv.4 + Black Lv.4: Cost 0.
    static SHAK: CardDef = CardDef {
        number: "T-SHAK",
        name: "シャッコウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yell4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BK4: CardDef = CardDef {
        number: "T-BK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Barrier));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("パタモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(3) && r.cost == 2)
        );
    }

    // [On Play]: draw 1, then (your turn) DNA digivolve 2 own Digimon into the hand [Shakkoumon].
    #[test]
    fn on_play_draws_then_dna_digivolves_into_shakkoumon() {
        let reg = Registry::new(vec![&CARD, &SHAK, &Y4, &BK4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-BK4"]));
        g.players[0].hand = vec!["BT23-027".into(), "T-SHAK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The one DNA window: the hand [Shakkoumon] + the two field sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SHAK",
                    &["T-Y4", "T-BK4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let shak = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-SHAK"))
            .expect("the DNA result is on the field");
        assert_eq!(
            shak.stack().len(),
            3,
            "both sources merged under the result"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1 || i.iid == 2),
            "the two sources are gone (merged)"
        );
        // ＜Draw 1＞ + the §8-2-3 DNA draw: deck 4 − 2.
        assert_eq!(c.players[0].deck.len(), 2, "box draw + DNA bonus draw");
    }

    // [When Digivolving]: the identical draw+DNA body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_draws_then_dna_digivolves_into_shakkoumon() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &SHAK, &Y4, &BK4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(2, &["T-BK4"]));
        g.players[0].hand = vec!["BT23-027".into(), "T-SHAK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SHAK",
                    &["BT23-027", "T-BK4"], // iid1's top is now BT23-027 (post-digivolve)
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let shak = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-SHAK"))
            .expect("the DNA result is on the field");
        assert_eq!(
            shak.stack().len(),
            4,
            "both sources (each 2 cards) merged under the result"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1 || i.iid == 2),
            "the two sources are gone (merged)"
        );
    }

    // Declining the gate: the draw still resolves, nothing merges.
    #[test]
    fn on_play_decline_gate_only_draws() {
        let reg = Registry::new(vec![&CARD, &SHAK, &Y4, &BK4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-BK4"]));
        g.players[0].hand = vec!["BT23-027".into(), "T-SHAK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "no DNA — the sources stay"
        );
        assert_eq!(c.players[0].deck.len(), 3, "only the ＜Draw 1＞ resolved");
        assert_eq!(c.players[0].hand.len(), 2, "T-SHAK + the drawn card");
    }

    // Inherited ＜Barrier＞: a stacked carrier gains the keyword; the printed icon is top-only.
    #[test]
    fn inherited_barrier_grant() {
        let reg = Registry::new(vec![&CARD, &Y4]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT23-027", "T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-Y4"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "inherited ＜Barrier＞ on the carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "no ＜Barrier＞ without the digivolution card"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the DNA target is chosen from the hand ＜Draw 1＞ produced. Empty
    // hand + a [Shakkoumon] on top of the deck and two legal sources on the field → no candidate and
    // no question.
    #[test]
    fn the_dna_target_never_comes_from_the_deck() {
        let reg = Registry::new(vec![&CARD, &SHAK, &Y4, &BK4]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-BK4"]));
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-SHAK".into()];
        let answers = [Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(3),
            Some("BT23-027".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 3 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-DNA shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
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
            "a [Shakkoumon] still in the deck is not a DNA target"
        );
    }
}
