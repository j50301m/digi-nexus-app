//! AD1-010 Garurumon（ガルルモン） — Digimon / Blue / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine /
//!   [Beast]/[ADVENTURE].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Omnimon] in text or w/[ADVENTURE] trait:
//!   Cost 2
//! [Effect]
//!   [On Play] [When Digivolving] ＜Draw 1＞
//!   [All Turns] When your Digimon or Tamers are played or digivolve, if any of them have
//!     [Greymon] or [Matt Ishida] in their names, this Digimon may digivolve into a Digimon card
//!     with [Garurumon] in its name in the hand without paying the cost.
//! [Inherited Effect] ＜Jamming＞ (This Digimon can't be deleted in battles against Security
//!   Digimon.)
//! [Security] (none)
//!
//! Q&A references: Q6077, Q6050, Q6078, Q6735.

use crate::card_query::catalog::ad1_010 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_010::EVO_CARD;
use crate::decision::prompt::catalog::ad1_010::EVO_GATE;

/// `[On Play]`/`[When Digivolving]`: ＜Draw 1＞ — mandatory, no player choice. On an empty deck
/// `Op::Draw` simply draws nothing; §1-2-3-2 deck-out is judged only at the draw phase
/// (`sim/turn.rs`).
fn draw_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// The box2 payoff: "this Digimon may digivolve into a Digimon card with [Garurumon] in its name
/// in the hand without paying the cost." SELF is the digivolve target; the hand card's printed
/// lines must accept self's current top — only the COST is waived (§16-26 family, EX9-012).
fn free_digivolve_self_into_garurumon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Distinct [Garurumon]-name Digimon hand cards whose lines accept SELF (§16-26 eligibility).
    let mut cards: Vec<usize> = Vec::new();
    for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GARURUMON.matches(&d)
        });
        if ok && ctx.blast_digivolve_sources(card).contains(&me) {
            cards.push(hand_index);
        }
    }
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVO_GATE, |ctx| {
        let picked = ctx.pick_from_cards_prompt(
            cards
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect(),
            1,
            1,
            &EVO_CARD,
        )?;
        let Some(into) = picked.first().and_then(|&i| cards.get(i)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: *into,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns]` `When::AnyCardPlayedOrAnyDigimonOrTamerDigivolved` (NEW-1 triple union): fires when any of
/// YOUR Digimon or Tamers are played or digivolve and the subject carries [Greymon] or
/// [Matt Ishida] in its name (the digivolve half judges the NEW top). → the free-digivolve payoff.
fn any_of_yours_played_or_digivolved_trigger(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    let subjects: Vec<Iid> = match &ctx.event {
        Event::CardsPlayed { .. } => ctx
            .event
            .plays()
            .iter()
            .map(|play| play.iid.clone())
            .collect(),
        Event::Digivolved { iid, .. } => vec![iid.clone()],
        _ => Vec::new(),
    };
    subjects.into_iter().any(|subject| {
        // Q6077: this box can NOT fire off THIS card's own digivolve (self's new top would carry the
        // watched name, but the box has left the top). A self PLAY never matches the name gate anyway
        // (self is named "Garurumon"), so the exclusion is only ever the Q6077 case.
        if subject == me {
            return false;
        }
        crate::find_instance(ctx.game, subject).map(|(p, _)| p) == Some(ctx.controller)
    })
}

fn any_of_yours_played_or_digivolved(ctx: &ActivationCtx) -> RunResult {
    let qualifies = |iid: Iid| {
        Some(iid.clone()) != ctx.self_iid.clone()
            && crate::find_instance(ctx.game, &iid)
                .is_some_and(|(owner, _)| owner == ctx.controller)
            && (ctx.matches_name(&iid, &query::NAME_CONTAINS_GREYMON)
                || ctx.matches_name(&iid, &query::NAME_CONTAINS_3))
    };
    let matches = match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx
            .event
            .plays()
            .iter()
            .any(|play| qualifies(play.iid.clone())),
        Event::Digivolved { iid, .. } => qualifies(iid),
        _ => false,
    };
    if matches {
        free_digivolve_self_into_garurumon(ctx)
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "AD1-010",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed line: Blue Lv.3, cost 2.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // SDC [ADVENTURE] half: Lv.3 w/[ADVENTURE] trait, cost 2 (no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Omnimon] in text: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            in_text: Some(TextToken::Omnimon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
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
                "[On Play] [When Digivolving] ＜Draw 1＞",
                "【登場時】【進化時】≪1ドロー≫",
                "【登場時】【進化時】《1抽》",
                "【登场时】【进化时】《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your Digimon or Tamers are played or digivolve, if any of them have [Greymon] or [Matt Ishida] in their names, this Digimon may digivolve into a Digimon card with [Garurumon] in its name in the hand without paying the cost.",
                "【お互いのターン】自分のデジモン/テイマーが登場/進化したとき、そのデジモン/テイマーが名称に「グレイモン」/「石田ヤマト」を含むなら、このデジモンを手札の名称に「ガルルモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方數碼寶貝/馴獸師登場/進化時，若該數碼寶貝/馴獸師的名稱包含「暴龍獸」/「石田大和」，該數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「加魯魯獸」的數碼寶貝卡。",
                "【双方的回合】当我方的数码宝贝/驯兽师登场/进化时，若该数码宝贝/驯兽师的名称中包含“暴龙兽”/“石田大和”，则可以不支付费用将此数码宝贝进化成手牌中的名称中包含“加鲁鲁兽”的数码宝贝卡牌。",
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
                run: |ctx| draw_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one(ctx),
            },
        ),
        Effect::new(
            When::AnyCardPlayedOrAnyDigimonOrTamerDigivolved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    any_of_yours_played_or_digivolved_trigger,
                )),
                run: |ctx| any_of_yours_played_or_digivolved(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited] ＜Jamming＞ — active while a digivolution card, any turn.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-FILL1".into(); 4];
        g
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL1",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Replicates the real BT5-007 identity (a RED Lv.3 Agumon on the `has_omnimon_in_text`
    // number allowlist): non-blue and non-[ADVENTURE], so of AD1-010's three digivolve routes ONLY
    // the `ConditionalDigivolveFrom` text half admits it.
    static AGU_BT5: CardDef = CardDef {
        number: "BT5-007",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Blue Lv.3 digivolve base (no watched name / trait / text).
    static BLUE3: CardDef = CardDef {
        number: "T-BLUE3",
        name: "Bluebasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Greymon]-NAMED Lv.4 with a Blue Lv.3 line (the box2 digivolve-half trigger).
    static GREY4: CardDef = CardDef {
        number: "T-GREY4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Garurumon]-name Lv.5 hand card whose Blue Lv.4 line accepts AD1-010's top (the free-
    // digivolve destination; §16-26 requirement re-validation must pass).
    static WGARU: CardDef = CardDef {
        number: "T-WGARU",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Matt Ishida]-named Tamer (the box2 Tamer-play-half trigger).
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // The SDC alternatives as data: the printed Blue Lv.3 line, the colourless [ADVENTURE] trait
    // line, and the [Omnimon]-text half riding `ConditionalDigivolveFrom` (all cost 2).
    #[test]
    fn sdc_data_lines() {
        assert!(
            CARD.digivolve.iter().any(|r| r.colors == [Color::Blue]
                && r.level == Some(3)
                && r.cost == 2
                && r.traits.is_empty()),
            "the printed Blue Lv.3 cost-2 line"
        );
        assert!(
            CARD.digivolve.iter().any(|r| r.colors.is_empty()
                && r.level == Some(3)
                && r.cost == 2
                && r.traits == ["アドベンチャー"]),
            "the SDC [ADVENTURE]-trait Lv.3 cost-2 line (no colour gate)"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Omnimon)
                    && r.level == Some(3)
                    && r.cost == 2),
            "the [Omnimon]-in-text SDC half"
        );
    }

    // SDC text half: a RED Lv.3 on the [Omnimon]-text allowlist digivolves into the BLUE AD1-010
    // for 2 — the printed Blue line and the [ADVENTURE] trait line both reject the source, so only
    // the `ConditionalDigivolveFrom` admits it (revert the pred → the digivolve is illegal).
    #[test]
    fn sdc_omnimon_text_lv3_digivolves_for_2() {
        let reg = Registry::new(vec![&CARD, &AGU_BT5, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT5-007"]));
        g.players[0].hand = vec!["AD1-010".into()];
        let mut e = Engine::new(g, &reg);
        // Box1 ＜Draw 1＞ is mandatory and decision-free; box2 is Q6077-excluded on the self
        // digivolve → the whole action resolves without pausing.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["BT5-007", "AD1-010"],
            "the [Omnimon]-text Lv.3 digivolved into AD1-010"
        );
        assert_eq!(c.memory, 8, "the SDC costs 2");
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the §8-1-3 digivolve draw + the [When Digivolving] ＜Draw 1＞"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // box1 [On Play]: ＜Draw 1＞ fires mandatorily — no gate, no pick.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = game();
        g.players[0].hand = vec!["AD1-010".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "＜Draw 1＞ is decision-free"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL1".to_string()],
            "the [On Play] ＜Draw 1＞ drew exactly 1"
        );
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(c.memory, 5, "only the play cost 5 was paid");
    }

    // box2 Tamer-play half: playing a [Matt Ishida]-named Tamer opens the gate and AD1-010
    // digivolves into the [Garurumon]-name hand card for FREE (only the Tamer's cost is paid; the
    // §8-1-3 draw fires — BlastDigivolve is a true digivolution).
    #[test]
    fn tamer_play_fires_free_digivolve_into_garurumon() {
        let reg = Registry::new(vec![&CARD, &MATT, &WGARU, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["AD1-010"]));
        g.players[0].hand = vec!["T-MATT".into(), "T-WGARU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_evo_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let is_evo_gate = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&EVO_GATE);
            if crate::card_test_choices::has_offered_selection(&e) && (is_evo_gate) {
                saw_evo_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if is_evo_gate => {
                    saw_evo_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_evo_gate, "the [Matt Ishida] Tamer play opened the gate");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["AD1-010", "T-WGARU"],
            "AD1-010 digivolved into the [Garurumon]-name hand card"
        );
        assert_eq!(
            c.memory, 8,
            "only the Tamer's cost 2 — the digivolve was free"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "Tamer played + T-WGARU consumed + the §8-1-3 blast-digivolve draw"
        );
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // box2 digivolve half: ANOTHER of your Digimon digivolving into a [Greymon]-name card also
    // fires the box (the `emit_digivolved` sweep half of the NEW-1 union).
    #[test]
    fn other_digimon_digivolving_into_greymon_fires_box() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &GREY4, &WGARU, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["AD1-010"]));
        g.players[0].battle.push(inst(2, &["T-BLUE3"]));
        g.players[0].hand = vec!["T-GREY4".into(), "T-WGARU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_evo_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let is_evo_gate = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&EVO_GATE);
            if crate::card_test_choices::has_offered_selection(&e) && (is_evo_gate) {
                saw_evo_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if is_evo_gate => {
                    saw_evo_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_evo_gate,
            "a digivolve INTO a [Greymon]-name card opened the gate"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["AD1-010", "T-WGARU"],
            "AD1-010 free-digivolved off the bystander trigger"
        );
        let other = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("other");
        assert_eq!(other.stack(), vec!["T-BLUE3", "T-GREY4"]);
        assert_eq!(c.memory, 8, "only the manual digivolve cost 2 was paid");
    }

    // Gate scoping: an OPPONENT'S [Greymon] play does NOT open the box ("when YOUR Digimon or
    // Tamers are played") — revert the own-side check → the gate appears.
    #[test]
    fn opponent_greymon_play_does_not_fire_box() {
        let reg = Registry::new(vec![&CARD, &GREY4, &WGARU, &FILL]);
        let mut g = game();
        g.turn = 1; // p1's turn → memory sits on p1's side (negative on the p0 axis)
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["AD1-010"]));
        g.players[0].hand = vec!["T-WGARU".into()];
        g.players[1].hand = vec!["T-GREY4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut saw_evo_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&EVO_GATE)
            {
                saw_evo_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !saw_evo_gate,
            "an opponent's play must not open the [All Turns] box"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack(), vec!["AD1-010"], "AD1-010 did not digivolve");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WGARU"),
            "the [Garurumon] hand card stays (the box never opened)"
        );
    }

    // Inherited ＜Jamming＞: granted while a digivolution card; NOT printed on the top role.
    #[test]
    fn inherited_jamming_granted_when_buried_only() {
        static HOST: CardDef = CardDef {
            number: "T-HOST1",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["AD1-010", "T-HOST1"]));
        g.players[0].battle.push(inst(2, &["AD1-010"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "the buried AD1-010 grants its host ＜Jamming＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "AD1-010 prints no ＜Jamming＞ of its own on top"
        );
    }
}
