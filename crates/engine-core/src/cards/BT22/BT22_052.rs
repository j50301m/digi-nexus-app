//! BT22-052 Leopardmon ACE（ドゥフトモンACE） — Digimon / Green / Lv.6 / DP 12000 / play 7 / Mega / Data /
//!   [Holy Warrior][Royal Knight][CS].
//! Digivolve: Green Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞
//!   [On Play] [When Digivolving] You may play 1 5000 DP or lower Digimon card from your hand without
//!     paying the cost. Then, all of your level 3 or higher Digimon gain ＜Blocker＞ until your
//!     opponent's turn ends.
//!   [All Turns] [Once Per Turn] When any of your other Digimon would leave the battle area, gain 2
//!     memory.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4905 — the `[All Turns]` gain-2-memory triggers SIMULTANEOUSLY with a would-leave prevent
//!   (e.g. BT20-100 The Last Guardian): you gain 2 memory EVEN IF the leave is ultimately prevented.

use crate::cards::prelude::*;

/// "1 5000 DP or lower Digimon card" — the optional free-play predicate.
fn le5000_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.dp().matches(|dp| dp <= 5000)
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT22-052");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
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

fn on_play(ctx: &Ctx) -> RunResult {
    if let Some(op) = pick_free_play_from_zones_step(ctx, &[Zone::Hand], le5000_digimon)? {
        Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            grant_blocker(ctx)
        }))
    } else {
        grant_blocker(ctx)
    }
}

fn grant_blocker(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::Blocker),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: Some(3),
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: until_their_turn_end(ctx),
    }]))
}

/// effect[3] `[All Turns][OPT]` `When::WouldLeaveBoard` board observer: when another of your Digimon would
/// leave the battle area, gain 2 memory.
fn other_would_leave_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (Some(m.iid.clone()) != ctx.self_iid.clone())
            && m.facts
                .as_ref()
                .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-052",
    name: "ドゥフトモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name.
    also_named: &["ドゥフトモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 5000 DP or lower Digimon card from your hand without paying the cost. Then, all of your level 3 or higher Digimon gain ＜Blocker＞ until your opponent's turn ends.",
                "【登場時】【進化時】自分の手札から、DP5000以下のデジモンカード1枚をコストを支払わずに登場できる。その後、相手のターン終了まで、Lv.3以上の自分のデジモン全ては≪ブロッカー≫を得る。",
                "【登場時】【進化時】從我方手牌中，1張DP值5000以下的數碼寶貝卡不需耗費消耗值即可登場。之後，在對方回合結束前，我方Lv.3以上的數碼寶貝全體獲得《格擋》。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张DP不高于5000的数码宝贝卡牌。此后，直到对方的回合结束为止，我方所有Lv.3或更高等级的数码宝贝获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your other Digimon would leave the battle area, gain 2 memory.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンがバトルエリアを離れるとき、メモリー+2。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝即將離開戰鬥區時，記憶體+2。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝将要离开战斗区时，内存值+2。",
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
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| other_would_leave_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ALLY3: CardDef = CardDef {
        number: "T-A3",
        name: "Ally3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY2: CardDef = CardDef {
        number: "T-A2",
        name: "Ally2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // {Hand}[Counter] ＜Blast Digivolve＞ (effect index 0): the Counter window on an opponent's
    // attack offers digivolving a field source into this card for free.
    #[test]
    fn counter_blast_digivolves_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // p0 is the attacker
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // p0 attacker
        g.players[1].battle.push(inst(2, &["T-S5"])); // p1's blast-digivolve source
        g.players[1].hand = vec!["BT22-052".into()];
        g.players[1].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-S5".into()]; // a security card so attacking the player is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-052")),
            "the source blast-digivolved into Leopardmon ACE for free"
        );
    }

    // [On Play] (effect index 1): playing Leopardmon ACE directly plays a ≤5000 Digimon free, then
    // grants Lv.3+ Digimon ＜Blocker＞.
    #[test]
    fn on_play_plays_small_then_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &SMALL, &ALLY3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-A3"])); // Lv.3 ally → gains ＜Blocker＞
        g.players[0].hand = vec!["BT22-052".into(), "T-SML".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SML")),
            "the ≤5000 Digimon was played free"
        );
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker));
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SML"))
            .unwrap();
        assert!(crate::has_keyword(c, &reg, played.iid, Property::Blocker));
    }

    #[test]
    fn icons_and_ace_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "ドゥフトモン"));
        assert!(crate::test_name_is(&CARD, "ドゥフトモンACE"));
    }

    // [When Digivolving]: play a ≤5000 Digimon free, then Lv.3+ Digimon gain ＜Blocker＞ (the existing
    // Lv.3 ally gets it; a Lv.2 ally does not).
    #[test]
    fn digivolve_plays_small_then_grants_blocker_to_lv3_plus() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SMALL, &ALLY3, &ALLY2, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S5"])); // digivolve source (becomes Leopardmon)
        g.players[0].battle.push(inst(2, &["T-A3"])); // Lv.3 ally → gains ＜Blocker＞
        g.players[0].battle.push(inst(3, &["T-A2"])); // Lv.2 ally → no ＜Blocker＞
        g.players[0].hand = vec!["BT22-052".into(), "T-SML".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SML")),
            "the ≤5000 Digimon was played free"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "Leopardmon (Lv.6) gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the Lv.3 ally gained ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 3, Property::Blocker),
            "the Lv.2 ally did NOT"
        );
    }

    // [All Turns] WouldLeave observer: when another of your Digimon leaves (deleted here), gain 2 memory.
    #[test]
    fn other_leaving_gains_2_memory() {
        // A Main-phase deleter that self-deletes the ally at iid 2.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ALLY3, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-052"])); // Leopardmon (the observer)
        g.players[0].battle.push(inst(2, &["T-A3"])); // the ally that will leave
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ally left the battle area"
        );
        assert_eq!(
            c.memory, 3,
            "gained 2 memory (1 → 3) when the OTHER Digimon left"
        );
    }
    #[test]
    fn declining_small_play_still_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &SMALL, &ALLY3]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-A3"]));
        g.players[0].hand = vec!["BT22-052".into(), "T-SML".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![])],
        );
        assert_eq!(e.committed().players[0].hand, vec!["T-SML".to_string()]);
        for iid in [1, 40] {
            assert!(crate::has_keyword(
                e.committed(),
                &reg,
                iid,
                Property::Blocker
            ));
        }
    }
}
