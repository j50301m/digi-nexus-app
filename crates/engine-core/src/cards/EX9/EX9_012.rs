//! EX9-012 MetalGreymon: Alterous Mode（メタルグレイモン：アルタラウスモード） — digimon / red·black / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine / [Cyborg]·[ADVENTURE].
//! Digivolve: colors red·black; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕「メタルグレイモン」:コスト1〔進化〕名称に「グレイモン」を含むLv.4/特徴に「アドベンチャー」を持つLv.4:コスト3
//! 【登場時】【進化時】DP8000以下の相手のデジモン1体を消滅させる。【自分のターン】名称に「ガルルモン」/「八神太一」を含む自分のデジモン/テイマーが登場したときか、自分のデジモンが名称に「ガルルモン」を含むデジモンに進化したとき、このデジモンを手札の名称に「グレイモン」を含むデジモンカードにコストを支払わずに進化できる。
//! Inherited: 【自分のターン】このデジモンをDP+4000。
//! Security: (none)

use crate::card_query::catalog::ex9_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_012::DELETE_PICK;
use crate::decision::prompt::catalog::ex9_012::EVO_CARD;
use crate::decision::prompt::catalog::ex9_012::EVO_GATE;

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with effective DP ≤8000.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// The free-digivolve payoff shared by both trigger halves: "this Digimon may digivolve into a
/// [Greymon]-name Digimon card in the hand without paying the cost." SELF is the digivolve target;
/// the hand card's printed lines must accept self's current top (only the cost is waived).
fn free_digivolve_self_into_greymon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Distinct [Greymon]-name Digimon hand cards whose lines accept SELF (§16-26 eligibility).
    let mut cards: Vec<usize> = Vec::new();
    for (hand_index, card) in ctx.game.own_hand().iter().enumerate() {
        let ok = ctx.registry.get(card).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GREYMON.matches(&d)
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

/// `[Your Turn]` `When::WhenPlayedOrYouDigivolve`: the play half fires when your Digimon carrying
/// [Garurumon] in name is played; the digivolve half fires when your Digimon digivolves into a
/// [Garurumon]-name card (the new top carries the name). Either → the free-digivolve payoff.
fn played_or_digivolve_garurumon_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false; // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    your_played_or_digivolved(ctx).into_iter().any(|subject| {
        // Q4754: this box can NOT fire when THIS card digivolves into a [Garurumon]-name card. If the
        // triggering instance IS self, self has just become a [Garurumon] card (no longer a
        // digivolve-into-[Greymon] source), so exclude it — the box watches OTHER Digimon digivolving.
        if subject == me {
            return false;
        }
        // Own side + the triggering instance's CURRENT top carries [Garurumon] (a digivolve makes the
        // card that just entered the top). Both the play half ("a [Garurumon]-name Digimon was played")
        // and the digivolve half ("digivolved into a [Garurumon]-name Digimon") share this one read.
        if crate::find_instance(ctx.game, &subject).map(|(p, _)| p) != Some(ctx.controller)
            || !ctx.matches_name(&subject, &query::NAME_CONTAINS_GARURUMON)
        {
            return false;
        }
        true
    })
}

fn played_or_digivolve_garurumon(ctx: &ActivationCtx) -> RunResult {
    free_digivolve_self_into_greymon(ctx)
}

/// `[Your Turn]` `When::WhenTamerPlayed`: fires when your Tamer carrying [Tai Kamiya] in its name is
/// played (the Tamer-play half the Digimon-gated dual-event box can't see). → the free-digivolve payoff.
fn tamer_played_tai_kamiya_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller || !ctx.matches_name(iid, &query::NAME_CONTAINS_3) {
            return false;
        }
        true
    })
}

fn tamer_played_tai_kamiya(ctx: &ActivationCtx) -> RunResult {
    free_digivolve_self_into_greymon(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX9-012",
    name: "メタルグレイモン：アルタラウスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Red/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [MetalGreymon]: Cost 1.
        DigivolveReq {
            name_exact: Some("メタルグレイモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 8000 DP or less.",
                "【登場時】【進化時】DP8000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值8000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于8000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "observe-play-digivolve",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon or Tamers with [Garurumon] or [Tai Kamiya] in their names are played or any of your Digimon digivolve into a Digimon with [Garurumon] in its name, this Digimon may digivolve into a Digimon card with [Greymon] in its name in the hand without paying the cost.",
                "【自分のターン】名称に「ガルルモン」/「八神太一」を含む自分のデジモン/テイマーが登場したときか、自分のデジモンが名称に「ガルルモン」を含むデジモンに進化したとき、このデジモンを手札の名称に「グレイモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【我方回合】我方名稱包含「加魯魯獸」/「八神太一」的數碼寶貝/馴獸師登場時、或我方數碼寶貝進化成名稱包含「加魯魯獸」的數碼寶貝時，此數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「暴龍獸」的數碼寶貝卡。",
                "【我方的回合】当我方名称中包含“加鲁鲁兽”/“八神太一”的数码宝贝/驯兽师登场时，或当我方数码宝贝进化成名称中包含“加鲁鲁兽”的数码宝贝时，可以不支付费用将此数码宝贝进化成手牌中的名称中包含“暴龙兽”的数码宝贝卡牌。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    played_or_digivolve_garurumon_trigger,
                )),
                run: |ctx| played_or_digivolve_garurumon(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(tamer_played_tai_kamiya_trigger)),
                run: |ctx| tamer_played_tai_kamiya(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Red/Black Lv.4 base to digivolve EX9-012 from (satisfies the printed OR line).
    static RB4: CardDef = CardDef {
        number: "T-RB4",
        name: "Redblackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with 8000 DP (≤8000 → deletable).
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Oppeightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with 9000 DP (>8000 → NOT deletable).
    static OPP9: CardDef = CardDef {
        number: "T-OPP9",
        name: "Oppninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Lv.6 hand card whose line accepts a Lv.5 [Cyborg]/[ADVENTURE] top.
    static GREYMON6: CardDef = CardDef {
        number: "T-GREY6",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A [Garurumon]-name Lv.4 Digimon to hard-play (fires the [Your Turn] play half).
    static GARURU4: CardDef = CardDef {
        number: "T-GARU4",
        name: "ガルルモン",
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

    // [On Play]: only the ≤8000-DP opponent is a delete candidate (the 9000-DP one is filtered out).
    // A [Tai Kamiya] Tamer — the [Your Turn] Tamer-play trigger.
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0) end-to-end: paying the printed play cost deletes the ≤8000 DP
    // opponent.
    #[test]
    fn on_play_end_to_end_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &RB4, &OPP8, &OPP9]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-012".into()];
        g.players[1].battle.push(inst(10, &["T-OPP8"]));
        g.players[1].battle.push(inst(11, &["T-OPP9"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 DP opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 DP one stayed"
        );
        assert_eq!(c.memory, 9 - 8, "the printed play cost was paid");
    }

    // [When Digivolving] (effect index 1) end-to-end: the same delete off the digivolve
    // registration.
    #[test]
    fn when_digivolving_end_to_end_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &RB4, &OPP8, &OPP9]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-RB4"]));
        g.players[0].hand = vec!["EX9-012".into()];
        g.players[0].deck = vec!["T-RB4".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP8"]));
        g.players[1].battle.push(inst(11, &["T-OPP9"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 DP opponent was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-012"),
            "it sits on its source"
        );
    }

    // [Your Turn] (effect index 3): playing a [Tai Kamiya] Tamer lets this Digimon blast-digivolve
    // into a [Greymon]-name hand card.
    #[test]
    fn tai_kamiya_play_offers_free_digivolve_into_greymon() {
        let reg = Registry::new(vec![&CARD, &RB4, &GREYMON6, &TAI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-012"]));
        g.players[0].hand = vec!["T-TAI".into(), "T-GREY6".into()];
        g.players[0].deck = vec!["T-RB4".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the [Greymon]-name hand card
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GREY6"),
            "it blast-digivolved into the [Greymon]-name card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAI")),
            "the [Tai Kamiya] Tamer entered play"
        );
    }

    #[test]
    fn on_play_deletes_only_le_8000() {
        let reg = Registry::new(vec![&CARD, &OPP8, &OPP9]);
        let answers = [Answer::Iids(vec![10])];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-012"]));
        g.players[1].battle.push(inst(10, &["T-OPP8"]));
        g.players[1].battle.push(inst(11, &["T-OPP9"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-012".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                            iid: expected_instance_0
                        } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                    "deletes the ≤8000-DP opponent, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [Your Turn]: playing a [Garurumon]-name Digimon lets EX9-012 free-digivolve into a
    // [Greymon]-name hand card. Revert-proof: the free digivolve only offers a hand card whose line
    // accepts EX9-012's Lv.5 top — MetalGreymon (Lv.5→Lv.6 line) qualifies.
    #[test]
    fn garurumon_play_offers_free_digivolve_into_greymon() {
        let reg = Registry::new(vec![&CARD, &RB4, &GARURU4, &GREYMON6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // EX9-012 already on the field over a Lv.4 base (a valid Lv.5 top for the hand card's line).
        g.players[0].battle.push(inst(1, &["T-RB4", "EX9-012"]));
        g.players[0].hand = vec!["T-GARU4".into(), "T-GREY6".into()];
        g.players[0].deck = vec!["T-RB4".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        // Hard-play the [Garurumon]-name Lv.4 (hand_idx 0) → fires the [Your Turn] play half.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_evo_gate = false;
        while r == StepResult::AwaitDecision && guard < 40 {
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_evo_gate,
            "the free-digivolve gate was offered on a [Garurumon] play"
        );
        let c = e.committed();
        // EX9-012's stack now has the [Greymon]-name hand card on top (it digivolved for free).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().iter().any(|s| s == "EX9-012"))
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GREY6"),
            "EX9-012 digivolved into the [Greymon]-name hand card for free"
        );
    }

    // [Your Turn]: playing a NON-[Garurumon] Digimon does NOT open the free-digivolve box.
    #[test]
    fn non_garurumon_play_does_not_offer_digivolve() {
        // A plain Lv.4 (no [Garurumon] in name) to hard-play.
        static PLAIN4: CardDef = CardDef {
            number: "T-P4",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RB4, &PLAIN4, &GREYMON6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-RB4", "EX9-012"]));
        g.players[0].hand = vec!["T-P4".into(), "T-GREY6".into()];
        g.players[0].deck = vec!["T-RB4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_evo_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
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
            "no free-digivolve gate for a non-[Garurumon] play"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GREY6"),
            "the [Greymon] hand card stays (the box never opened)"
        );
    }

    // Inherited [Your Turn] +4000 DP applies only on your turn.
    #[test]
    fn inherited_your_turn_dp_4000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-012", "T-HOST"]));
        g.turn = 0;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 4000);
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
    }
}
