//! EX6-035 Cherubimon ACE（ケルビモンACE） — Digimon / Green·Yellow / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Cherub]·[Three Great Angels].
//! Digivolve: Green/Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Antylamon]: Cost 3 / purple [Cherubimon]: Cost 1.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   ＜Alliance＞
//!   [On Play] [When Digivolving] You may play 1 green or yellow level 4 or lower Digimon card from
//!     your hand without paying the cost. Then, until the end of your opponent's turn, 1 of their
//!     Digimon gets -4000 DP for each of your other Digimon.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3756 — the -DP hits ONE target only (you choose 1 opponent Digimon; it gets -4000 × your
//!   other-Digimon count; you can NOT spread it across multiple). Q3757 — the "then" -DP part
//!   activates even if you do NOT play a Digimon from hand. Q5726/Q5727 — ordering: the whole
//!   [On Play]/[When Digivolving] resolves FIRST (the played Digimon's own [On Play] and any 0-DP
//!   deletion wait until after "then"), so the just-played Digimon IS on the field and counts toward
//!   "your other Digimon" for the -DP scaling.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_035::DEBUFF_PICK;

/// A green-or-yellow LEVEL-4-or-lower Digimon card (the `[On Play]/[When Digivolving]` play target).
fn green_or_yellow_lv4_or_lower(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Green | Color::Yellow))
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞: digivolve a legal source into Cherubimon ACE for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX6-035");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "may digivolve" → OPTIONAL pick (0..=1); declining = decline the counter.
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

/// `[On Play]/[When Digivolving]`: optional free play of a green/yellow Lv.≤4 Digimon from hand;
/// THEN debuff one opponent Digimon from the fresh board.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.self_iid.clone();
    let Some(play) =
        pick_free_play_from_zones_step(ctx, &[Zone::Hand], green_or_yellow_lv4_or_lower)?
    else {
        return debuff_other_digimon(ctx, me);
    };
    Ok(Outcome::then_sequence(vec![play], move |ctx, _| {
        debuff_other_digimon(ctx, me)
    }))
}

fn debuff_other_digimon(ctx: &Ctx, me: Option<Iid>) -> RunResult {
    let count = ctx.all_digimons(Filter::your_digimon().exclude(me)).len();
    if count > 0
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -4000 * count as i32,
            duration: until_their_turn_end(ctx),
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-035",
    name: "ケルビモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    // §4-24: the printed "Green/Yellow Lv.5: Cost 4" line = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Antylamon]: Cost 3 (bare exact name, any colour).
        DigivolveReq {
            cost: 3,
            name_exact: Some("アンティラモン"),
            ..DigivolveReq::EMPTY
        },
        // purple [Cherubimon]: Cost 1 (purple AND bare exact [Cherubimon]).
        DigivolveReq {
            colors: &[Color::Purple],
            cost: 1,
            name_exact: Some("ケルビモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CHERUB,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    also_named: &["ケルビモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Alliance,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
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
                "[On Play] [When Digivolving] You may play 1 green or yellow level 4 or lower Digimon card from your hand without paying the cost. Then, until the end of your opponent's turn, 1 of their Digimon gets -4000 DP for each of your other Digimon.",
                "【登場時】【進化時】自分の手札から、緑/黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、相手のターン終了まで、相手のデジモン1体を他の自分のデジモン1体ごとに、DP-4000。",
                "【登場時】【進化時】從我方手牌中，1張綠色/黃色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，在對方回合結束前，我方每有1隻其他的數碼寶貝，對方1隻數碼寶貝的DP值-4000。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张等级不高于Lv.4的绿色/黄色数码宝贝卡牌。此后，直到对方的回合结束为止，我方场上每存在1只其它的数码宝贝，对方1只数码宝贝的DP-4000。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Lv.5 source (standard digivolve base into Cherubimon ACE).
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "アンティラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A green Lv.4 Digimon (the free-play target).
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "トゥルイエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain friendly (counts toward "your other Digimon").
    static FRIEND: CardDef = CardDef {
        number: "T-FRND",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // A trait-less Green Lv.5 body — the blast source.
    static T_SRC5: CardDef = CardDef {
        number: "T-SRC5B",
        name: "Src5bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static T_ATK: CardDef = CardDef {
        number: "T-ATKB",
        name: "Attackbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static T_JUNK: CardDef = CardDef {
        number: "T-JUNKB",
        name: "Junkbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAY_LOCK: CardDef = CardDef {
        number: "T-LOCK",
        name: "Playlockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::NoEffectDigimonPlays,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack Cherubimon ACE
    // digivolves out of hand onto the Green Lv.5 source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &T_SRC5, &T_ATK, &T_JUNK]);
        let mut g = base();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.players[0].battle.push(inst(1, &["T-SRC5B"]));
        g.players[0].hand = vec!["EX6-035".into()];
        g.players[0].security = vec!["T-JUNKB".into()];
        g.players[0].deck = vec!["T-JUNKB".into(); 4];
        g.players[1].battle.push(inst(20, &["T-ATKB"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                // Only the counter window is raised: no green/yellow Lv.4 in hand to free-play
                // and no OTHER own Digimon, so the scaling debuff is 0 and asks nothing.
                Answer::Iids(vec![1]),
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
            Some("EX6-035"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [On Play] (effect index 1): a from-hand play free-plays the green Lv.4 from hand and then
    // debuffs an opponent Digimon by 4000 per OTHER own Digimon.
    #[test]
    fn on_play_free_plays_then_scaling_debuff() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &FRIEND, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-FRND"]));
        g.players[0].hand = vec!["EX6-035".into(), "T-G4".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // yes, free-play a green/yellow Lv.4
                Answer::Indices(vec![0]), // the green Lv.4 in hand
                Answer::Iids(vec![20]),   // the scaling -4000 DP target
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G4")),
            "the green Lv.4 was played from hand for free"
        );
        assert_eq!(
            c.memory,
            8 - 7,
            "only Cherubimon's printed play cost was paid"
        );
    }

    #[test]
    fn ace_alias_properties_and_special_lines() {
        assert!(crate::test_name_is(&CARD, "ケルビモン"), "ACE alias");
        assert!(crate::test_name_is(&CARD, "ケルビモンACE"));
        assert!(
            CARD.properties.contains(&Property::Overflow(4)),
            "＜Overflow (-4)＞"
        );
        assert!(
            CARD.properties.contains(&Property::Alliance),
            "＜Alliance＞"
        );
        assert!(
            CARD.properties.contains(&Property::BlastDigivolve),
            "＜Blast Digivolve＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("アンティラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ケルビモン")
                    && r.cost == 1
                    && r.colors == [Color::Purple])
        );
    }

    // [When Digivolving]: play a green Lv.4 from hand, THEN 1 opp Digimon gets -4000 × (your other
    // Digimon count). With the played Lv.4 + one other friendly present, count = 2 → -8000 DP.
    #[test]
    fn scaling_debuff_counts_other_digimon_including_the_played_one() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN4, &FRIEND, &OPP, &JUNK]);
        let mut g = base();
        // The digivolve source (becomes Cherubimon ACE — NOT an "other" Digimon).
        g.players[0].battle.push(inst(1, &["T-G5"]));
        // One pre-existing OTHER friendly Digimon.
        g.players[0].battle.push(inst(2, &["T-FRND"]));
        g.players[0].hand = vec!["EX6-035".into(), "T-G4".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // §8-1-3 draw
        // One opponent Digimon (the -DP target). 11000 − 8000 = 3000 (survives, so we can assert DP).
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play-gate yes
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the green Lv.4
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-035")),
            "digivolved into Cherubimon ACE"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G4")),
            "played the green Lv.4 for free"
        );
        // Other friendlies during the -DP: the pre-existing Friendmon + the just-played Turuiemon = 2.
        // 11000 − 4000×2 = 3000.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "target got -8000 DP (2 other Digimon)"
        );
    }

    #[test]
    fn refused_free_play_does_not_add_to_the_debuff_count() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP, &PLAY_LOCK]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-035".into(), "T-G4".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(20, &["T-LOCK"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        assert!(e.committed().players[0].hand.iter().any(|c| c == "T-G4"));
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 11000);
    }

    #[test]
    fn declining_an_available_free_play_still_debuffs() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &FRIEND, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-FRND"]));
        g.players[0].hand = vec!["EX6-035".into(), "T-G4".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_optional_step = false;
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![]), Answer::Iids(vec![10])],
            |d| {
                if d.prompt.label.as_ref() == Some(&GATED_PLAY_PICK_PROMPT) {
                    saw_optional_step = true;
                    assert_eq!(d.prompt.intent, PickIntent::Choose);
                }
            },
        );
        assert!(
            saw_optional_step,
            "the available free play asked an optional-step question"
        );
        assert!(e.committed().players[0].hand.iter().any(|c| c == "T-G4"));
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 7000);
    }

    // Q3757: the -DP part fires even without playing a Digimon from hand. Declining the play still
    // debuffs the opponent by -4000 × (other-Digimon count).
    #[test]
    fn debuff_fires_even_when_declining_the_play() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &FRIEND, &OPP, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[0].battle.push(inst(2, &["T-FRND"])); // 1 other friendly
        g.players[0].hand = vec!["EX6-035".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The Antylamon source matches both the Green Lv.5 (cost 4) and named [Antylamon]
                // (cost 3) digivolve lines → a cost mode-choice. Either is fine here.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the play
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Only the pre-existing Friendmon is "other" (no play) → -4000. 11000 − 4000 = 7000.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000,
            "declined play → -4000 (1 other Digimon)"
        );
    }

    // No other friendly Digimon → count is 0 → no -DP applied.
    #[test]
    fn no_other_digimon_no_debuff() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &OPP, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G5"])); // becomes Cherubimon (not "other")
        g.players[0].hand = vec!["EX6-035".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                // Antylamon source → cost mode-choice (see sibling test).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "resolved to idle");
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            11000,
            "no other Digimon → no -DP"
        );
    }
}
