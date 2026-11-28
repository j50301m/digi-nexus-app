//! BT21-042 GeoGreymon（ジオグレイモン） — Digimon / Yellow·Red / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Dinosaur].
//! Digivolve: Yellow·Red Lv.3: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in
//!   name and [Dinosaur] trait: Cost 2.
//! [Effect]
//!   [All Turns] [Once Per Turn] When any of your [Marcus Damon]s are played, this Digimon may digivolve
//!     into a yellow Digimon card with [RizeGreymon] in its name in the hand without paying the cost.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! (no official Q&A)
//!
//! Q&A references: Q1740.

use crate::card_query::catalog::bt21_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_042::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt21_042::DIGIVOLVE_PICK;

/// "a yellow Digimon card with [RizeGreymon] in its name".
fn yellow_rizegreymon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Yellow)
        && query::NAME_CONTAINS_RIZEGREYMON.matches(&d)
}

/// The hand slots this Digimon may digivolve into — the engine's own enumeration on the very axes
/// the op below declares, narrowed by the face's own "yellow, [RizeGreymon] in its name".
fn eligible_slots(ctx: &Ctx, me: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_042::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &yellow_rizegreymon,
    )
}

/// `[All Turns][OPT]` `When::WhenTamerPlayed`: when a friendly [Marcus Damon] is played, THIS Digimon
/// may digivolve into a yellow [RizeGreymon]-name hand card for free.
fn on_marcus_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let CardPlayFacts {
            iid: played,
            player,
            ..
        } = play.receipt();
        // "any of YOUR [Marcus Damon]s are played".
        if *player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, played.clone())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_2))
        {
            return false;
        }
        true
    })
}

fn on_marcus_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let hand_cands: Vec<usize> = eligible_slots(ctx, me.clone());
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt21_042::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-042",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Yellow/Red Lv.3 cost 3 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Agumon] in name AND [Dinosaur] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When any of your [Marcus Damon]s are played, this Digimon may digivolve into a yellow Digimon card with [RizeGreymon] in its name in the hand without paying the cost.",
            "【お互いのターン】[ターンに1回]自分の「大門大」が登場したとき、このデジモンを手札の名称に「ライズグレイモン」を含む黄のデジモンカードにコストを支払わずに進化できる。",
            "【雙方回合】［每回合1次］我方的「大門大」登場時，此數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「進昇暴龍獸」的黃色數碼寶貝卡。",
            "【双方的回合】[每回合1次]当我方的“大门大”登场时，可以不支付费用将此数码宝贝进化成手牌中的名称中包含“跃升暴龙兽“的黄色数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_marcus_played_trigger)),
            run: |ctx| on_marcus_played(ctx),
        },
    )],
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

    static MARCUS: CardDef = CardDef {
        number: "T-MAR",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static RIZE: CardDef = CardDef {
        number: "T-RIZE",
        name: "ライズグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    /// Same name and colour, but its only line wants a BLUE Lv.4 source.
    static RIZE_BLUE_LINE: CardDef = CardDef {
        number: "T-RIZEB",
        name: "ライズグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Runs to idle, recording whether a yes/no gate was asked and every card list it offered.
    fn run_to_idle(e: &mut Engine<'_>, mut r: StepResult) -> (bool, Vec<Vec<CardId>>) {
        let mut gate = false;
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(e) {
                gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        (gate, offered)
    }

    // [All Turns]: playing a [Marcus Damon] lets GeoGreymon digivolve into a hand RizeGreymon for free.
    #[test]
    fn marcus_played_digivolves_into_rizegreymon_free() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &RIZE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // GeoGreymon (a Lv.4 source) on field; Marcus Damon + RizeGreymon in hand.
        g.players[0].battle.push(inst(1, &["BT21-042"]));
        g.players[0].hand = vec!["T-MAR".into(), "T-RIZE".into()];
        g.players[0].deck = vec!["T-RIZE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Marcus Damon
        let _ = run_to_idle(&mut e, r);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ジオグレイモン");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-RIZE"),
            "digivolved into RizeGreymon"
        );
        assert_eq!(c.memory, 5, "the digivolve was free");
    }

    // Q1740: waiving the cost does not waive the requirements — a blue Lv.4 line refuses this
    // yellow/red Lv.4 source. With nothing to digivolve into, the gate is not even asked.
    #[test]
    fn a_source_the_printed_line_rejects_is_never_asked_about() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &RIZE_BLUE_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-042"]));
        g.players[0].hand = vec!["T-MAR".into(), "T-RIZEB".into()];
        g.players[0].deck = vec!["T-RIZEB".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let (gate, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts the source → no gate");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ジオグレイモン");
        assert_eq!(me.stack(), ["BT21-042"], "the stack is untouched");
        assert_eq!(c.players[0].hand, ["T-RIZEB"], "the card stayed in hand");
        assert_eq!(c.memory, 5);
    }

    // With a usable RizeGreymon beside the unusable one, the gate IS asked and only the card a
    // printed line accepts is offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &RIZE, &RIZE_BLUE_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-042"]));
        g.players[0].hand = vec!["T-MAR".into(), "T-RIZEB".into(), "T-RIZE".into()];
        g.players[0].deck = vec!["T-RIZE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let (gate, offered) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            offered,
            vec![vec!["T-RIZE".to_string()]],
            "the blue-line RizeGreymon is not a candidate"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ジオグレイモン");
        assert_eq!(me.stack_top().map(String::as_str), Some("T-RIZE"));
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-RIZEB"),
            "the blue-line copy stayed in hand"
        );
    }
}
