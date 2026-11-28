//! AD1-001 Greymon（グレイモン） — Digimon / Red / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine /
//!   [Dinosaur]/[ADVENTURE].
//! Digivolve: Red Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Omnimon] in text or w/[ADVENTURE] trait:
//!   Cost 2
//! [Effect]
//!   [On Play] [When Digivolving] You may return 1 card with [Greymon], [Garurumon] or [Omnimon]
//!     in its name from your trash to the hand.
//!   [All Turns] When your Digimon or Tamers are played or digivolve, if any of them have
//!     [Garurumon] or [Tai Kamiya] in their names, this Digimon may digivolve into a Digimon card
//!     with [Greymon] in its name in the hand without paying the cost.
//! [Inherited Effect] ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1
//!   of your opponent's unsuspended Digimon with the highest DP.)
//! [Security] (none)
//!
//! Q&A references: Q6050, Q4754, Q6051, Q6735.

use crate::card_query::catalog::ad1_001 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_001::EVO_CARD;
use crate::decision::prompt::catalog::ad1_001::EVO_GATE;
use crate::decision::prompt::catalog::ad1_001::RETURN_GATE;
use crate::decision::prompt::catalog::ad1_001::RETURN_PICK;

/// box1 target: ANY card (no card-type gate — "1 card") with [Greymon], [Garurumon] or
/// [Omnimon] in its name (§2-3-1-3 contains, alias-aware).
fn greymon_garurumon_or_omnimon_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
        || query::PRINTED_2.matches(&d)
        || query::NAME_CONTAINS_OMNIMON.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: you may return 1 matching card from the trash to the hand
/// (labeled gate → mandatory pick; skipped silently with no candidate — the EX12-010 shape).
fn return_one_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(greymon_garurumon_or_omnimon_name)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&picked) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((trash_idx, _)) = cands.get(picked).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The box2 payoff: "this Digimon may digivolve into a Digimon card with [Greymon] in its name in
/// the hand without paying the cost." SELF is the digivolve target; the hand card's printed lines
/// must accept self's current top — only the COST is waived (§16-26 family, EX9-012).
fn free_digivolve_self_into_greymon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Distinct [Greymon]-name Digimon hand cards whose lines accept SELF (§16-26 eligibility).
    let mut cards: Vec<usize> = Vec::new();
    for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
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
/// YOUR Digimon or Tamers are played or digivolve and the subject carries [Garurumon] or
/// [Tai Kamiya] in its name (the digivolve half judges the NEW top). → the free-digivolve payoff.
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
        // Q6050: this box can NOT fire off THIS card's own digivolve (self's new top would carry the
        // watched name, but the box has left the top). A self PLAY never matches the name gate anyway
        // (self is named "Greymon"), so the exclusion is only ever the Q6050 case.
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
            && (ctx.matches_name(&iid, &query::PRINTED_2)
                || ctx.matches_name(&iid, &query::NAME_CONTAINS_2))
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
        free_digivolve_self_into_greymon(ctx)
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "AD1-001",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed line: Red Lv.3, cost 2.
        DigivolveReq {
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::ADVENTURE],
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
                "[On Play] [When Digivolving] You may return 1 card with [Greymon], [Garurumon] or [Omnimon] in its name from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、名称に「グレイモン」/「ガルルモン」/「オメガモン」を含むカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張名稱包含「暴龍獸」/「加魯魯獸」/「奧米加獸」的卡片放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张名称中包含“暴龙兽”/“加鲁鲁兽”/“奥米加兽”的卡牌放回到手牌中。",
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
                "[All Turns] When your Digimon or Tamers are played or digivolve, if any of them have [Garurumon] or [Tai Kamiya] in their names, this Digimon may digivolve into a Digimon card with [Greymon] in its name in the hand without paying the cost.",
                "【お互いのターン】自分のデジモン/テイマーが登場/進化したとき、そのデジモン/テイマーが名称に「ガルルモン」/「八神太一」を含むなら、このデジモンを手札の名称に「グレイモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方數碼寶貝/馴獸師登場/進化時，若該數碼寶貝/馴獸師的名稱包含「加魯魯獸」/「八神太一」，該數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「暴龍獸」的數碼寶貝卡。",
                "【双方的回合】当我方的数码宝贝/驯兽师登场/进化时，若该数码宝贝/驯兽师的名称中包含“加鲁鲁兽”/“八神太一”，则可以不支付费用将此数码宝贝进化成手牌中的名称中包含“暴龙兽”的数码宝贝卡牌。",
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
                run: |ctx| return_one_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_one_from_trash(ctx),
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
        // [Inherited] ＜Raid＞ — active while a digivolution card, any turn.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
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
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Replicates the real BT5-020 identity (a BLUE Lv.3 Gabumon on the `has_omnimon_in_text`
    // number allowlist): non-red and non-[ADVENTURE], so of AD1-001's three digivolve routes ONLY
    // the `ConditionalDigivolveFrom` text half admits it.
    static GABU_BT5: CardDef = CardDef {
        number: "BT5-020",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Red Lv.3 digivolve base (no watched name / trait / text).
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Redbasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Garurumon]-NAMED Lv.4 with a Red Lv.3 line (the box2 digivolve-half trigger, and the
    // box1 return target when trashed).
    static GARU4: CardDef = CardDef {
        number: "T-GARU4",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Lv.5 hand card whose Red Lv.4 line accepts AD1-001's top (the free-
    // digivolve destination; §16-26 requirement re-validation must pass).
    static MGREY: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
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
        ..CardDef::EMPTY
    };
    // A [Tai Kamiya]-named Tamer (the box2 Tamer-play-half trigger).
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A trash card matching NONE of the three names (never a box1 candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN1",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // SDC text half: a BLUE Lv.3 on the [Omnimon]-text allowlist digivolves into the RED AD1-001
    // for 2 — the printed Red line and the [ADVENTURE] trait line both reject the source, so only
    // the `ConditionalDigivolveFrom` admits it (revert the pred → the digivolve is illegal).
    #[test]
    fn sdc_omnimon_text_lv3_digivolves_for_2() {
        let reg = Registry::new(vec![&CARD, &GABU_BT5, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT5-020"]));
        g.players[0].hand = vec!["AD1-001".into()];
        let mut e = Engine::new(g, &reg);
        // Trash is empty → the [When Digivolving] box1 is skipped silently → Idle.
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
            vec!["BT5-020", "AD1-001"],
            "the [Omnimon]-text Lv.3 digivolved into AD1-001"
        );
        assert_eq!(c.memory, 8, "the SDC costs 2");
        assert_eq!(c.players[0].hand.len(), 1, "the §8-1-3 digivolve draw");
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // box1 [On Play]: gate → pick → the [Garurumon]-named trash card returns to the hand; the
    // non-matching trash card is never a candidate and stays.
    #[test]
    fn on_play_returns_garurumon_named_card_from_trash() {
        let reg = Registry::new(vec![&CARD, &GARU4, &PLAIN, &FILL]);
        let mut g = game();
        g.players[0].hand = vec!["AD1-001".into()];
        g.players[0].trash = vec!["T-GARU4".into(), "T-PLAIN1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            c.players[0].hand.iter().any(|x| x == "T-GARU4"),
            "the [Garurumon]-named card returned to the hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN1".to_string()],
            "the non-matching card was never a candidate"
        );
        assert_eq!(c.memory, 5, "only the play cost 5 was paid");
    }

    // box1 [When Digivolving]: digivolving via the base Red line also fires the shared handler
    // (box #1, not [On Play]'s #0).
    #[test]
    fn when_digivolving_returns_garurumon_named_card_from_trash() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3AD01",
            name: "T-SRC3AD01",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &GARU4, &PLAIN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC3AD01"]));
        g.players[0].hand = vec!["AD1-001".into()];
        g.players[0].trash = vec!["T-GARU4".into(), "T-PLAIN1".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GARU4"),
            "the [Garurumon]-named card returned to the hand"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-001"));
    }

    // box2 Tamer-play half: playing a [Tai Kamiya]-named Tamer opens the gate and AD1-001
    // digivolves into the [Greymon]-name hand card for FREE (only the Tamer's cost is paid; the
    // §8-1-3 draw fires — BlastDigivolve is a true digivolution).
    #[test]
    fn tamer_play_fires_free_digivolve_into_greymon() {
        let reg = Registry::new(vec![&CARD, &TAI, &MGREY, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["AD1-001"]));
        g.players[0].hand = vec!["T-TAI".into(), "T-MGREY".into()];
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
        assert!(saw_evo_gate, "the [Tai Kamiya] Tamer play opened the gate");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["AD1-001", "T-MGREY"],
            "AD1-001 digivolved into the [Greymon]-name hand card"
        );
        assert_eq!(
            c.memory, 8,
            "only the Tamer's cost 2 — the digivolve was free"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "Tamer played + T-MGREY consumed + the §8-1-3 blast-digivolve draw"
        );
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // box2 digivolve half: ANOTHER of your Digimon digivolving into a [Garurumon]-name card also
    // fires the box (the `emit_digivolved` sweep half of the NEW-1 union).
    #[test]
    fn other_digimon_digivolving_into_garurumon_fires_box() {
        let reg = Registry::new(vec![&CARD, &RED3, &GARU4, &MGREY, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["AD1-001"]));
        g.players[0].battle.push(inst(2, &["T-RED3"]));
        g.players[0].hand = vec!["T-GARU4".into(), "T-MGREY".into()];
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
            "a digivolve INTO a [Garurumon]-name card opened the gate"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["AD1-001", "T-MGREY"],
            "AD1-001 free-digivolved off the bystander trigger"
        );
        let other = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("other");
        assert_eq!(other.stack(), vec!["T-RED3", "T-GARU4"]);
        assert_eq!(c.memory, 8, "only the manual digivolve cost 2 was paid");
    }

    // Gate scoping: an OPPONENT'S [Garurumon] play does NOT open the box ("when YOUR Digimon or
    // Tamers are played") — revert the own-side check → the gate appears.
    #[test]
    fn opponent_garurumon_play_does_not_fire_box() {
        let reg = Registry::new(vec![&CARD, &GARU4, &MGREY, &FILL]);
        let mut g = game();
        g.turn = 1; // p1's turn → memory sits on p1's side (negative on the p0 axis)
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["AD1-001"]));
        g.players[0].hand = vec!["T-MGREY".into()];
        g.players[1].hand = vec!["T-GARU4".into()];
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
        assert_eq!(host.stack(), vec!["AD1-001"], "AD1-001 did not digivolve");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MGREY"),
            "the [Greymon] hand card stays (the box never opened)"
        );
    }

    // Inherited ＜Raid＞: granted while a digivolution card; NOT printed on the top role.
    #[test]
    fn inherited_raid_granted_when_buried_only() {
        static HOST: CardDef = CardDef {
            number: "T-HOST1",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["AD1-001", "T-HOST1"]));
        g.players[0].battle.push(inst(2, &["AD1-001"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "the buried AD1-001 grants its host ＜Raid＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Raid),
            "AD1-001 prints no ＜Raid＞ of its own on top"
        );
    }
}
