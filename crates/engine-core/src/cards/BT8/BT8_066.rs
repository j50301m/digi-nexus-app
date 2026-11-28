//! BT8-066 Hisyaryumon（ヒシャリュウモン） — Black Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Beast Dragon]/[X-Antibody], Vaccine.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [Your Turn] When one of your effects places a digivolution card under this Digimon, you
//!         may digivolve this Digimon into a Digimon card in your hand with [X-Antibody] in its
//!         traits by paying its digivolution cost. When this Digimon would digivolve with this
//!         effect, reduce the digivolution cost by 1.
//! Inherited: [Opponent's Turn] While this Digimon has [X-Antibody] in its traits, it gains ＜Reboot＞.
//!            (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Security: (none)
//!
//! Q&A references: Q1504, Q1748.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_066::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt8_066::DIGIVOLVE_PICK;

fn when_under_placed(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When ONE OF YOUR EFFECTS places a digivolution card under THIS Digimon."
    match ctx.event.clone() {
        Event::UnderPlaced { host, by, .. } if host == me && by == ctx.controller => {}
        _ => return Ok(Outcome::Nothing),
    }
    // Q1748: requirements NOT ignored — offer only hand [X-Antibody]-trait Digimon whose printed
    // digivolve line ACCEPTS this Digimon's current top.
    let cands: Vec<(usize, CardId)> = ctx
        .blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::bt8_066::TRAIT_EXACT_1.matches(&d)
        })
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&picked) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(picked).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // "by paying its digivolution cost … reduce the digivolution cost by 1" — the §16-26
        // requirement-RESPECTING op pays cheapest accepting printed line − 1 (floor 0).
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-066",
    name: "ヒシャリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When one of your effects places a digivolution card under this Digimon, you may digivolve this Digimon into a Digimon card in your hand with [X-Antibody] in its traits by paying its digivolution cost. When this Digimon would digivolve with this effect, reduce the digivolution cost by 1.",
            "【自分のターン】自分の効果でこのデジモンの進化元が増えたとき、手札の特徴に「X抗体」を持つデジモンカードにこのデジモンからコストを支払って進化できる。この効果で進化するとき、支払う進化コスト-1。",
            "【我方回合】因我方的效果增加此數碼寶貝的進化元時，可使此數碼寶貝耗費消耗值進化成手牌中擁有「X抗體」特徵的數碼寶貝卡。以此效果進化時，耗費進化消耗值-1。",
            "【我方的回合】当此数码宝贝的进化源因我方的效果而增加时，可以支付费用将此数码宝贝进化成手牌中拥有“X抗体”特征的数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_under_placed(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| crate::card_query::catalog::bt8_066::TRAIT_EXACT_1.matches(&d))
            },
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An X-Antibody Lv.6 hand card whose printed line "black Lv.5: cost 4" ACCEPTS Hisyaryumon
    // (black Lv.5) → digivolve target.
    static X_TARGET: CardDef = CardDef {
        number: "T-XTGT",
        name: "Xtargetmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // An X-Antibody Lv.6 whose line requires a RED Lv.5 → does NOT accept Hisyaryumon (Q1748: not offered).
    static X_TARGET_RED: CardDef = CardDef {
        number: "T-XTGTR",
        name: "Xtargetred",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // The field source whose top card gets placed under Hisyaryumon (the under-placement trigger).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An actor whose [Main] places iid 20 (SRC) under iid 1 (Hisyaryumon) — a field-source
    // `Op::PlaceUnderAsDigivolution` (the placement that emits `Event::UnderPlaced`).
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(20),
                            host: _ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A non-X-Antibody Lv.6 top — carries the Hisyaryumon inherited box but lacks the trait.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    // effect[0]: a field-source effect places a card under Hisyaryumon → on your turn, you may
    // digivolve it into a hand [X-Antibody] Digimon whose line accepts it, paying line cost (4) − 1 = 3.
    #[test]
    fn under_placement_digivolves_into_x_antibody_for_cost_minus_one() {
        let reg = Registry::new(vec![&CARD, &X_TARGET, &X_TARGET_RED, &SRC, &PLACER]);
        let mut g = base_game();
        // iid 1: Hisyaryumon (black Lv.5) on top.
        g.players[0].battle.push(inst(1, &["BT8-066"]));
        g.players[0].battle.push(inst(20, &["T-SRC"])); // the source to place under
        let mut actor = inst(30, &["T-PLACER"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        g.players[0].hand = vec!["T-XTGT".into(), "T-XTGTR".into()]; // valid + invalid (red line)
        g.players[0].deck = vec!["T-SRC".into(); 3]; // §8-1-3 draw
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 30 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                DecisionKind::ChooseCards { options, .. } => {
                    // Q1748: only the black-Lv5-accepting target is offered (the red-line one rejected).
                    assert!(
                        options.iter().all(|c| c == "T-XTGT"),
                        "the red-line [X-Antibody] (reqs unmet) must not be offered, got {options:?}"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-XTGT"),
            "digivolved into the X-Antibody target"
        );
        assert!(
            me.stack().iter().any(|x| x == "BT8-066"),
            "Hisyaryumon is now a digivolution card"
        );
        // Paid line cost (4) − 1 = 3 (the §8-1-3 draw doesn't touch memory; the placement is free).
        assert_eq!(
            mem_before - c.memory,
            3,
            "paid the accepting line cost (4) reduced by 1"
        );
    }

    // effect[0] declines: opting NO at the gate leaves Hisyaryumon as-is (the under-placement still
    // happened — the digivolve is the optional rider).
    #[test]
    fn declining_leaves_hisyaryumon() {
        let reg = Registry::new(vec![&CARD, &X_TARGET, &SRC, &PLACER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-066"]));
        g.players[0].battle.push(inst(20, &["T-SRC"]));
        let mut actor = inst(30, &["T-PLACER"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        g.players[0].hand = vec!["T-XTGT".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 30 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the digivolve
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT8-066"),
            "still Hisyaryumon (declined)"
        );
        // The under-placement DID happen: SRC is now a digivolution card under Hisyaryumon.
        assert!(
            me.stack().iter().any(|x| x == "T-SRC"),
            "the card was placed under (the trigger's premise)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XTGT"),
            "the X-Antibody target stayed in hand"
        );
    }

    // Inherited ＜Reboot＞: the box is `ActiveAt::Inherited`, so Hisyaryumon must be a digivolution
    // card UNDER a carrier whose CURRENT top has [X-Antibody] ("this Digimon" = the carrier, §4-3-3)
    // — a naked Hisyaryumon on top scans as `ActiveAt::Top` and its inherited box is dormant.
    #[test]
    fn inherited_reboot_when_carrier_x_antibody_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &X_TARGET, &PLAIN_TOP]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn (controller = p0)
        // An [X-Antibody] carrier over Hisyaryumon → the carrier has the trait → granted ＜Reboot＞.
        g.players[0].battle.push(inst(1, &["BT8-066", "T-XTGT"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "an [X-Antibody] carrier over Hisyaryumon grants ＜Reboot＞ on the opponent's turn"
        );
        // A non-X top over Hisyaryumon → the carrier's current traits lack [X-Antibody] → no ＜Reboot＞.
        g.players[0].battle.push(inst(2, &["BT8-066", "T-PLN"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "a non-[X-Antibody] top → no granted ＜Reboot＞"
        );
    }

    // [Opponent's Turn] gate: no ＜Reboot＞ on the controller's own turn.
    #[test]
    fn no_reboot_on_your_own_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.turn = 0; // controller's own turn
        g.players[0].battle.push(inst(1, &["BT8-066"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "[Opponent's Turn] only — no ＜Reboot＞ on your own turn"
        );
    }
}
