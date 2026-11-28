//! BT5-086 Omnimon（オメガモン） — White Digimon, Lv.7, DP 14000, play cost 15, Mega, [Holy Warrior]/[Royal
//! Knight], Vaccine.
//! Digivolve: Red/Blue Lv.6: Cost 4.
//! Effect: [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!           memory.)
//!         [When Digivolving] Unsuspend this Digimon.
//!         [All Turns] If an opponent's effect would delete this Digimon or return it to its owner's
//!           hand or deck, you may prevent it from leaving play by trashing a level 6 Digimon card
//!           in this card's digivolution cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_086::LEAVE_GATE;
use crate::decision::prompt::catalog::bt5_086::LEAVE_PICK;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

fn when_digivolving_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "When THIS Digimon would leave" — self-replacement only (the W6 board sweep also dispatches
        // WouldLeave to OTHER instances; another card's leave must neither prompt nor fire here).
        if iid != host {
            return false;
        }
        // "If an OPPONENT's effect would …": only an opponent-effect-caused leave triggers this. A
        // battle/rule leave (`by_player == None`) or one by YOUR OWN effect is excluded.
        if by_player != Some(1 - ctx.controller) {
            return false;
        }
        // Candidate cost = a LEVEL-6 Digimon card among this Digimon's OWN digivolution cards (below the
        // top). Build (stack_index, card) pairs; pick one to trash.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| {
                d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(6)
            }),
            count: CostCardCount::Exact(1),
            prompt: &LEAVE_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT5-086",
    name: "オメガモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(15),
    // Official "RedBlue 4 from Lv.6" = a [Red] Lv.6 OR a [Blue] Lv.6 source (two ALTERNATIVE
    // single-colour lines, per BT3-112 Omnimon's `[red,black]`=OR convention) — NOT a single
    // source that must be BOTH colours (`colors: &[Red, Blue]` in ONE req means AND).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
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
                "[All Turns] If an opponent's effect would delete this Digimon or return it to its owner's hand or deck, you may prevent it from leaving play by trashing a level 6 Digimon card in this card's digivolution cards.",
                "【お互いのターン】このデジモンが相手の効果で消滅するときか、相手の効果で手札、デッキに戻るとき、このデジモンの進化元のLv.6のデジモンカード1枚を破棄することで、このデジモンは消滅せず、手札、デッキに戻らない。",
                "【雙方回合】此數碼寶貝因對方的效果消滅時，或因對方的效果放回手牌、卡組時，廢除1張此數碼寶貝的進化元中Lv.6的數碼寶貝卡，使此數碼寶貝不會消滅，不會放回手牌、卡組。",
                "【双方的回合】当此数码宝贝因对方的效果将要被消灭时，或因对方的效果将要放回到手牌、卡组时，可丢弃此数码宝贝进化源中的1张Lv.6数码宝贝卡牌，并使此数码宝贝不会被消灭，不会放回到手牌、卡组。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Unsuspend this Digimon.",
                "【進化時】このデジモンをアクティブにする。",
                "【進化時】此數碼寶貝置為活動狀態。",
                "【进化时】将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_unsuspend(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes 1 of YOUR Digimon (an effect-driven leave).
    fn del(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(true)
    }

    // box1/box2: [When Digivolving] grants ＜Blitz＞ and unsuspends self.
    #[test]
    fn when_digivolving_grants_blitz_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        // A suspended Lv.6 (it attacked) about to digivolve into Omnimon.
        g.players[0].battle.push(stack_of(1, &["T-L6"]));
        g.players[0].hand = vec!["BT5-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Two [When Digivolving] effects resolve (player orders them); no pick beyond ordering.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blitz),
            "gained ＜Blitz＞"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended by [When Digivolving]"
        );
    }

    // box3: an opponent's delete is prevented by trashing a Lv.6 digivolution card.
    #[test]
    fn opponent_delete_prevented_by_trashing_lv6_digivolution() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's delete effect (an opponent effect to p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -2;
        g.next_iid = 20;
        // p0's Omnimon stack: [Lv.5, Lv.6, Omnimon(top)] — a Lv.6 digivolution card to trash.
        let mut omni = stack_of(1, &["T-L5", "T-L6", "BT5-086"]);
        omni.suspended = false;
        g.players[0].battle.push(omni);
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // p1 picks Omnimon to delete.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // p0's WouldLeave gate: pay to prevent.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // p0 picks which Lv.6 under-card to trash (the candidate list — index 0).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let omni = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(omni.is_some(), "Omnimon did NOT leave (W6 paid)");
        // The Lv.6 (T-L6) was trashed from the stack; the Lv.5 base + Omnimon top remain.
        assert_eq!(
            omni.unwrap().stack(),
            vec!["T-L5".to_string(), "BT5-086".to_string()],
            "the Lv.6 digivolution card was trashed as the cost"
        );
        // The trashed digivolution card goes to ITS OWNER's trash — p0 (whose Omnimon it is).
        assert!(c.players[0].trash.iter().any(|x| x == "T-L6"));
    }

    // §15-7-2 / Q2006 + Q2002: p0 also controls a BT10-084 Tactimon with NO digivolution
    // cards of its own. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so 0 of the 1 card the cost asked for
    // is removed, the "by trashing" condition is unmet, and Omnimon is deleted after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &LV6,
            &LV5,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -2;
        g.next_iid = 20;
        let mut omni = stack_of(1, &["T-L5", "T-L6", "BT5-086"]);
        omni.suspended = false;
        g.players[0].battle.push(omni);
        g.players[0].battle.push(stack_of(2, &["BT10-084"])); // bare Tactimon — nothing to give
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 1 ⇒ the cost is unmet ⇒ Omnimon was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "Tactimon had nothing to give — the redirect trashed nothing"
        );
    }
}
