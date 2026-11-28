//! ST15-12 WarGreymon ACE（ウォーグレイモンACE） — Black Digimon, Lv.6, DP 11000, play cost 6, Mega, [Dragonkin], Vaccine.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name: Cost 3
//!         {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         ＜Blocker＞
//!         [All Turns][Once Per Turn] When a card is removed from a security stack, you may
//!           unsuspend this Digimon.
//!         [Special Rule] ＜Overflow (-4)＞ (When this card would move from the battle area or under
//!           a card to another area, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: ＜Blocker＞, ＜Blast Digivolve＞ icon, and ＜Overflow (-4)＞ (enforced by A4).
//!
//! References: §16-26, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_12::UNSUSPEND_SELF_PROMPT;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    // §16-26: pick one of the controller's battle-area Digimon that meets WarGreymon's digivolve
    // requirements (the cost is waived, the requirements are not).
    let sources = ctx.blast_digivolve_sources("ST15-12");
    if sources.is_empty() {
        return Ok(Outcome::Nothing); // no legal source → nothing to digivolve
    }
    // ＜Blast Digivolve＞ = "one of your Digimon MAY digivolve" → an OPTIONAL pick (0..=1). When this
    // is the sole Counter, declining the source IS declining the counter (the engine skips the
    // separate choose-counter prompt then) — so the player sees ONE combined popup.
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn when_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "you may unsuspend this Digimon" — optional.
    if !ctx.activation_gate(&UNSUSPEND_SELF_PROMPT)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-12",
    name: "ウォーグレイモンACE",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            // The printed cost-area line "Black 3 from Lv.5" carries NO name
            // requirement; folding [Greymon] into it deleted "any black Lv.5" entirely.
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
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
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("グレイモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "WarGreymon" too.
    also_named: &["ウォーグレイモン"],
    properties: &[
        Property::Blocker,
        Property::BlastDigivolve,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "{手札}【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is removed from a security stack, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］安全區卡片減少時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black Lv.5 with [Greymon] in its name — a legal Blast-Digivolve source for WarGreymon.
    static GREY5: CardDef = CardDef {
        number: "T-GREY5",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A black Lv.5 NOT named Greymon — NOT a legal source (requirements aren't waived).
    static NOTGREY5: CardDef = CardDef {
        number: "T-NG5",
        name: "Othermon",
        card_type: CardType::Digimon,
        // PURPLE, not black. This card prints two lines — "Black 3 from Lv.5" and
        // "Lv.5 w/[Greymon] in name" — so a BLACK Lv.5 is a legal Blast source however it is
        // named. Only an off-colour, non-[Greymon] Lv.5 has no legal line, which is the state
        // this test is about.
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTR",
        name: "SecTrasher",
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
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_and_digivolve_line() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-12"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        // also_named lets "WarGreymon" match for name requirements.
        assert!(crate::test_name_is(&CARD, "ウォーグレイモン"));
        assert!(crate::test_name_is(&CARD, "ウォーグレイモンACE"));
    }

    #[test]
    fn hand_counter_blast_digivolves_during_an_attack() {
        // p0 (turn player) attacks p1's Digimon. At counter timing p1 may activate the
        // {Hand}[Counter] ＜Blast Digivolve＞ from hand, digivolving their [Greymon] Lv.5 into
        // WarGreymon for cost 0.
        let reg = Registry::new(vec![&CARD, &GREY5, &NOTGREY5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // p0 attacker
        // p1 (defender): a [Greymon] Lv.5 source (suspended so it can be attacked) + WarGreymon in hand.
        let mut src = stack_of(2, &["T-GREY5"]);
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST15-12".into()];
        g.players[1].deck = vec!["T-GREY5".into()]; // for the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // p0 attacks the suspended [Greymon] Lv.5.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // Then its source pick: the eligible [Greymon] Lv.5 (iid 2) digivolves into WarGreymon
        // for cost 0.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("Greymon"))
            .expect("the original printed condition is offered");
        let mut r = e.answer_choice(Answer::Number(selected as i32));
        // Resolve any remaining block/decline prompts (declined with an empty Iids).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        let c = e.committed();
        // The [Greymon] Lv.5 (iid 2) digivolved INTO WarGreymon for cost 0 (memory unchanged on p1).
        let inst = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on field");
        assert_eq!(
            inst.stack_top().map(String::as_str),
            Some("ST15-12"),
            "digivolved into WarGreymon"
        );
        assert_eq!(
            inst.stack().len(),
            2,
            "WarGreymon stacked on the Greymon source"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "ST15-12"),
            "left the hand"
        );
    }

    #[test]
    fn single_hand_counter_decline_skips_the_blast() {
        // §11-3-1 "may": the counter window is where a lone ＜Blast Digivolve＞ hand counter is
        // declined — choosing nothing in it leaves the board exactly as it was.
        let reg = Registry::new(vec![&CARD, &GREY5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        let mut src = stack_of(2, &["T-GREY5"]);
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST15-12".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision,
            "the counter window opens even for a lone hand counter"
        );
        assert!(
            matches!(
                e.decision().expect("the window").kind,
                DecisionKind::ChooseCards { min: 0, max: 1, .. }
            ),
            "the window, not the ＜Blast Digivolve＞ source pick, is the first question"
        );
        // Choose nothing in the window ⇒ no ＜Blast Digivolve＞ at all.
        let mut r = e.answer_choice(Answer::Indices(Vec::new()));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        if let Some(inst) = c.players[1].battle.iter().find(|i| i.iid == 2) {
            assert_eq!(
                inst.stack_top().map(String::as_str),
                Some("T-GREY5"),
                "the source was NOT digivolved"
            );
        }
        assert!(
            c.players[1].hand.iter().any(|x| x == "ST15-12"),
            "the declined counter stayed in hand"
        );
    }

    // Ruling 87 / §15-14-1-4: the pick in the counter window is the declaration, so a ＜Blast
    // Digivolve＞ declined at its source pick is still logged as activated. It has no "by X"
    // cost, so no cost line follows (§15-7-2 is about a cost that was not executed).
    #[test]
    fn a_declined_blast_digivolve_is_logged_as_activated_without_a_cost_line() {
        let reg = Registry::new(vec![&CARD, &GREY5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        let mut src = stack_of(2, &["T-GREY5"]);
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST15-12".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // Ruling 87: taking the offer IS the declaration; the decline this test is about
        // happens at the SOURCE pick below.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let events = e.events();
        assert!(
            events.iter().any(
                |ev| matches!(ev, ClientEvent::EffectActivated { source, .. }
                if source.card.as_deref() == Some("ST15-12"))
            ),
            "the declined counter is still logged as activated: {events:?}"
        );
        assert!(
            !events
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "declining is not a cost that failed — no cost line: {events:?}"
        );
    }

    #[test]
    fn hand_counter_not_offered_without_a_legal_source() {
        // p1 holds WarGreymon but their only Digimon is NOT a [Greymon] Lv.5 → no legal Blast
        // source → the counter is not offered (the attack resolves with no counter decision).
        let reg = Registry::new(vec![&CARD, &NOTGREY5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        let mut src = stack_of(2, &["T-NG5"]); // purple Lv.5, not named Greymon: no legal line
        src.suspended = true;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST15-12".into()];
        let mut e = Engine::new(g, &reg);
        // No legal Blast source ⇒ no counter offered ⇒ the attack resolves straight to the battle
        // (the 4000 attacker vs the 9000 Lv.5 → attacker deleted). No AwaitDecision for a counter.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "ST15-12"),
            "WarGreymon stayed in hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker lost the battle"
        );
    }

    #[test]
    fn overflow_loses_4_memory_when_leaving_the_field() {
        // §4-19: when WarGreymon (an ＜Overflow (-4)＞ ACE) leaves the battle area, its controller
        // loses 4 memory. Delete it via a battle loss and check the memory marker moved by 4.
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5; // p0's POV: +5
        // Force WarGreymon to leave the field deterministically via the §17-1-3-1 rule check: a
        // -11000 DP buff drops it to 0 DP, so the next settle deletes it (a field leave) → Overflow.
        let mut wg = stack_of(1, &["ST15-12"]);
        wg.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-11000),
            crate::DurationData::ThisTurn, // §17-1-3-1: DP 0 → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(wg);
        let mut e = Engine::new(g, &reg);
        // Any action settles §17, deleting the 0-DP WarGreymon → ＜Overflow (-4)＞ fires.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "WarGreymon left (0 DP)"
        );
        // p0 lost 4 memory: +5 → +1 (p0-signed marker).
        assert_eq!(c.memory, 1, "Overflow(-4): p0 lost 4 memory");
    }

    #[test]
    fn unsuspends_when_security_removed_if_chosen() {
        let reg = Registry::new(vec![&CARD, &SEC_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut wg = stack_of(1, &["ST15-12"]);
        wg.suspended = true;
        g.players[0].battle.push(wg);
        g.players[0].battle.push(stack_of(2, &["T-SECTR"])); // trashes p1's security top
        g.players[1].security = vec!["T-SECTR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // "you may unsuspend" → yes
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
    }
}
