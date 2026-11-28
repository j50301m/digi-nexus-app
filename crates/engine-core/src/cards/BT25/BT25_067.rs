//! BT25-067 Sealsdramon（シールズドラモン） — Digimon / Black·Purple / Lv.4 / DP 5000 / play 4 / Champion / Virus /
//!   [Cyborg]/[D-Brigade]/[ACCEL].
//! Digivolve: Black·Purple Lv.3: Cost 3 (§4-24 dual dump row = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[D-Brigade]/[ACCEL] trait: Cost 2
//!   (the "/" trait OR = two lines).
//! [Effect]
//!   [Your Turn] When any of your [D-Brigade] or [ACCEL] trait Digimon are played, this Digimon
//!     may digivolve into a [D-Brigade] or [ACCEL] trait Digimon card in the hand with the cost
//!     reduced by 2.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q6365.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_067::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_067::DIGIVOLVE_PICK;

/// The trait gate shared by the trigger (played Digimon) and the target (hand card).
fn dbrigade_or_accel(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt25_067::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt25_067::TRAIT_EXACT_2.matches(&d)
}

/// `[Your Turn]` "when any of your [D-Brigade]/[ACCEL] Digimon are played, this Digimon may
/// digivolve into a hand [D-Brigade]/[ACCEL] Digimon card with the cost reduced by 2."
fn on_trait_digimon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "any of YOUR … Digimon"
        }
        // Q6365: `iid` may be this very card — the broadcast includes the self-play.
        let Some(played) = top_card_def(ctx.game, ctx.registry, iid) else {
            return false;
        };
        if !dbrigade_or_accel(&played) {
            return false;
        }
        true
    })
}

fn on_trait_digimon_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "with the cost reduced by 2" — requirements ENFORCED; the card's own restriction is the
    // [D-Brigade]/[ACCEL] trait on a Digimon card.
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt25_067::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| dbrigade_or_accel(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().filter_map(|&i| hand.get(i).cloned()).collect();
        let Some(&hand_index) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt25_067::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-067",
    name: "シールズドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 dual printed line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[D-Brigade]/[ACCEL] trait: Cost 2 (trait OR).
        DigivolveReq {
            level: Some(3),
            traits: &["D-ブリガード"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["アクセル"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::ACCEL,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When any of your [D-Brigade] or [ACCEL] trait Digimon are played, this Digimon may digivolve into a [D-Brigade] or [ACCEL] trait Digimon card in the hand with the cost reduced by 2.",
            "【自分のターン】特徴「D-ブリガード」/「アクセル」を持つ自分のデジモンが登場したとき、このデジモンを手札の特徴「D-ブリガード」/「アクセル」を持つデジモンカードに支払うコスト-2で進化できる。",
            "【我方回合】我方擁有「D-旅團」/「加速器」特徵的數碼寶貝登場時，此數碼寶貝可以耗費消耗值-2進化成手牌中擁有「D-旅團」/「加速器」特徵的數碼寶貝卡。",
            "【我方的回合】当我方拥有“D-旅团”/“ACCEL”特征的数码宝贝登场时，可以将此数码宝贝以需支付的费用-2进化成手牌中拥有“D-旅团”/“ACCEL”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(on_trait_digimon_played_trigger)),
            run: |ctx| on_trait_digimon_played(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A cheap [D-Brigade] Rookie whose play fires the trigger.
    static DBRIG: CardDef = CardDef {
        number: "T-DBRIG",
        name: "Brigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    // A Lv.5 [D-Brigade] whose line ACCEPTS a black Lv.4 (Sealsdramon) at cost 3.
    static NEXT: CardDef = CardDef {
        number: "T-NEXT",
        name: "Nextmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    // A Lv.5 [ACCEL] whose line does NOT accept Sealsdramon (red source required).
    static BADLINE: CardDef = CardDef {
        number: "T-BADLINE",
        name: "Badlinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // Main line: your [D-Brigade] play → Sealsdramon digivolves for line cost 3 − 2 = 1.
    #[test]
    fn digivolves_for_line_cost_minus_two() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &NEXT, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-067"]));
        g.players[0].hand = vec!["T-DBRIG".into(), "T-NEXT".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            me.and_then(|i| i.stack_top()).map(String::as_str),
            Some("T-NEXT"),
            "digivolved into the hand card"
        );
        // 6 − 3 (Brigmon play) − 1 (line cost 3 reduced by 2) = 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "paid the reduced digivolve cost"
        );
        // Hand: 2 − played 1 − consumed 1 + §8-1-3 draw 1 = 1.
        assert_eq!(c.players[0].hand.len(), 1, "digivolve drew 1");
    }

    // Q6365: playing Sealsdramon ITSELF triggers its own effect.
    #[test]
    fn triggers_on_its_own_play() {
        let reg = Registry::new(vec![&CARD, &NEXT, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-067".into(), "T-NEXT".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&DIGIVOLVE_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "Q6365: the self-play fired the trigger");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NEXT")),
            "digivolved on top of the just-played Sealsdramon"
        );
    }

    // A hand card whose printed line does NOT accept Sealsdramon is never offered.
    #[test]
    fn unaccepting_line_excluded() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &BADLINE, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-067"]));
        g.players[0].hand = vec!["T-DBRIG".into(), "T-BADLINE".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no gate — the only trait card has no accepting line"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-BADLINE"),
            "kept in hand"
        );
        // 6 − 3 (Brigmon play) and nothing more.
        assert_eq!(crate::memory_from(c, 0), 3, "nothing was paid");
    }

    // With both trait cards in hand only the one whose line accepts the black Lv.4 is offered.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &BADLINE, &NEXT, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-067"]));
        g.players[0].hand = vec!["T-DBRIG".into(), "T-BADLINE".into(), "T-NEXT".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-NEXT".to_string()],
                        "the red-line [ACCEL] card is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-NEXT"),
            "the accepted card is the one that landed"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-BADLINE"),
            "the rejected card stayed in hand"
        );
    }

    // A non-trait play never triggers.
    #[test]
    fn plain_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &NEXT]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-067"]));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-NEXT".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no decision for a non-[D-Brigade]/[ACCEL] play"
        );
    }

    // Static shape: OR-split colour lines + the two trait lines + inherited DP.
    #[test]
    fn static_shape() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["D-ブリガード"] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 2)
        );

        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-067", "T-PLAIN"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 1000,
            "[All Turns] +1000"
        );
    }
}
