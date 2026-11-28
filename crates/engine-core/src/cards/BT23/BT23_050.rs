//! BT23-050 Ankylomon（アンキロモン） — Digimon / Black·Yellow / Lv.4 / DP 5000 / play 5 / Champion / Free /
//!   [Ankylosaur]·[Hudie]·[CS].
//! Digivolve: Yellow·Blue Lv.3: Cost 3. [Special Digivolution Condition] [Digivolve]
//!   [Armadillomon]/Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -2000 DP until their turn ends.
//!     Then, if it's your turn, 2 of your Digimon may DNA digivolve into [Shakkoumon] in the hand.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//!
//! Q&A references: Q5317, Q5318, Q5319.

use crate::card_query::catalog::bt23_050 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_050::DEBUFF_PICK;

use crate::decision::prompt::catalog::bt23_050::DNA_SET_PROMPT;

/// A DNA-capable hand card named exactly [Shakkoumon] (bare bracket = `name_is`, alias-aware).
fn shakkoumon_dna(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && query::NAME_EXACT_SHAKKOUMON.matches(&d)
}

fn debuff_then_dna(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) 1 opponent Digimon gets -2000 DP until their turn ends (mandatory when a target exists).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -2000,
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        dna_from_hand(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| dna_from_hand(ctx)))
    }
}

fn dna_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // (2) "Then, if it's YOUR TURN, 2 of your Digimon MAY DNA digivolve into [Shakkoumon] in the hand."
    if ctx.game.turn() == p {
        let dna_hand: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(shakkoumon_dna))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let source_pool: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
        if !dna_hand.is_empty()
            && source_pool.len() >= 2
            && let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: dna_hand,
                },
                DnaSourceSlots::optional_pool(source_pool),
                None,
                &DNA_SET_PROMPT,
            )?
        {
            ops.push(Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT23-050",
    name: "アンキロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Yellow·Blue Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[Armadillomon]/Lv.3 w/[CS] trait: Cost 2" — a bare
        // [Armadillomon] EXACT-name line OR a Lv.3 [CS]-trait line.
        DigivolveReq {
            cost: 2,
            name_exact: Some("アルマジモン"),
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
        crate::TypeTrait::ANKYLOSAUR,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Blocker],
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
            "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -2000 DP until their turn ends. Then, if it's your turn, 2 of your Digimon may DNA digivolve into [Shakkoumon] in the hand.",
            "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-2000。その後、自分のターンなら、自分のデジモン2体で手札の「シャッコウモン」にジョグレス進化できる。",
            "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-2000。之後，若是我方回合，可將我方2隻數碼寶貝合體進化成手牌中的「古神獸」。",
            "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-2000。此后，若在我方的回合中，则可以将我方2只数码宝贝合步进化成手牌中的“土偶兽”。",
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
                run: |ctx| debuff_then_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_then_dna(ctx),
            },
        ),
    ],
    // Inherited ＜Blocker＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YEL4: CardDef = CardDef {
        number: "T-YEL4",
        name: "Yel4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The DNA target: black Lv.4 + yellow Lv.4 → Shakkoumon (BT23-050 is black, YEL4 is yellow).
    static SHAKKO: CardDef = CardDef {
        number: "T-SHAKKO",
        name: "シャッコウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: -2000 the opponent, then DNA digivolve this card + the yellow Lv.4 into the
    // hand [Shakkoumon].
    #[test]
    fn on_play_debuffs_then_dna_digivolves_into_shakkoumon() {
        let reg = Registry::new(vec![&CARD, &FOE, &YEL4, &SHAKKO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50; // the played Ankylomon gets iid 50
        g.players[0].battle.push(inst(2, &["T-YEL4"]));
        g.players[0].hand = vec!["BT23-050".into(), "T-SHAKKO".into()];
        g.players[0].deck = vec!["T-YEL4".into(); 3]; // §8-2-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DNA_SET_PROMPT) {
                assert_eq!(crate::effective_dp(e.game(), &reg, 10), 4000);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // -2000
                // The one DNA window: the hand [Shakkoumon] + Ankylomon (iid 50) + the Lv.4.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SHAKKO",
                    &["BT23-050", "T-YEL4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000 - 2000,
            "the opponent Digimon got -2000 DP"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHAKKO")),
            "the two Digimon DNA digivolved into the hand [Shakkoumon]"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 || i.iid == 50),
            "both DNA sources merged (no longer separate instances)"
        );
    }

    // [When Digivolving]: the identical debuff+DNA body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_debuffs_then_dna_digivolves_into_shakkoumon() {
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
        let reg = Registry::new(vec![&CARD, &SRC3, &FOE, &YEL4, &SHAKKO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(2, &["T-YEL4"]));
        g.players[0].hand = vec!["BT23-050".into(), "T-SHAKKO".into()];
        g.players[0].deck = vec!["T-YEL4".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DNA_SET_PROMPT) {
                assert_eq!(crate::effective_dp(e.game(), &reg, 10), 4000);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SHAKKO",
                    &["BT23-050", "T-YEL4"], // iid1's top is now BT23-050 (post-digivolve)
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000 - 2000,
            "the opponent Digimon got -2000 DP"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHAKKO")),
            "the two Digimon DNA digivolved into the hand [Shakkoumon]"
        );
    }

    // Inherited ＜Blocker＞ while buried + the printed ＜Blocker＞.
    #[test]
    fn blocker_printed_and_inherited() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-050", "T-TOP"])); // buried under TOP
        g.players[0].battle.push(inst(2, &["BT23-050"])); // itself on top
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier gains inherited ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }
}
