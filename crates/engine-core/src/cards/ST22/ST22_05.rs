//! ST22-05 Sakuyamon ACE（サクヤモンACE） — Yellow Digimon, Lv.6, DP 11000, play cost 6, Mega, [Shaman], Data.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] [Sakuyamon: Maid Mode]: Cost 1
//!         {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card
//!           without paying the cost.)
//!         ＜Alliance＞
//!         [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1
//!           [Pipe Fox] Token. (Digimon/Yellow/6000 DP/＜Blocker＞) Then, you may use 1 Option
//!           card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers
//!           without paying the cost.
//!         [Special Rule] ＜Overflow (-4)＞
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26, template ST15-12/ST20-11): pick one
//!   controller Digimon satisfying a printed line (only the COST is waived) and digivolve it
//!   into this card for cost 0.
//!
//! References: §15-14-1, §16-24, §2-3-1-2, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_05::TOKEN_GATE;

use crate::decision::prompt::catalog::st22_05::OPTION_PICK;

// {Hand}[Counter] ＜Blast Digivolve＞ (§16-26): a source must meet a printed requirement line
// (only the cost is waived); declining the sole hand counter declines the counter (ST15-12).
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("ST22-05");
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

// The triple-timing box: optional token, THEN the independent optional free Option use.
fn token_then_free_option(ctx: &Ctx) -> RunResult {
    if ctx.pick_yesno_prompt(&TOKEN_GATE)? {
        return Ok(Outcome::then_sequence(
            vec![Op::CreateToken {
                player: ctx.controller,
                token: "ST22-TOKEN01".to_string(),
                count: 1,
            }],
            |ctx, _| use_after_token(ctx),
        ));
    }
    use_after_token(ctx)
}

fn use_after_token(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    free_option_use_step(
        ctx,
        FreeOptionSources::HandOrUnderTamer,
        &mut ops,
        |d| {
            onmyojutsu_or_plug_in(
                &d,
                &crate::card_query::catalog::st22_05::TRAIT_EXACT_1,
                &crate::card_query::catalog::st22_05::TRAIT_EXACT_2,
            )
        },
        &OPTION_PICK,
    )?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST22-05",
    name: "サクヤモンACE",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] — §2-3-1-2 bare [X] = EXACT name.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("サクヤモン：巫女モード"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — also match "Sakuyamon".
    also_named: &["サクヤモン"],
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
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 [Pipe Fox] Token. (Digimon/Yellow/6000 DP/＜Blocker＞) Then, you may use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターンに1回]「管狐」（デジモン・黄・DP6000・≪ブロッカー≫）トークン1体を登場できる。その後、自分の手札かテイマーの下から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］1隻「管狐」（數碼寶貝・黃・DP6000・《格擋》）的指示物可以登場。之後，從我方手牌中或馴獸師下面，1張擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值即可使用。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以登场1只“管狐”（数码宝贝·黄色·DP6000·《阻挡者》）的替代卡。此后，可以从我方手牌中或驯兽师的下方，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌。",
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
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| token_then_free_option(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5Y: CardDef = CardDef {
        number: "T-SRC5Y",
        name: "Yellowmegamon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TGT: CardDef = CardDef {
        number: "T-TGT",
        name: "Targmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow [Onmyōjutsu] Option — the free-use candidate; [Main] draw 1.
    static OPT_ONMYO: CardDef = CardDef {
        number: "T-ONMYO",
        name: "Onmyo Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ONMY_JUTSU],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        let token = crate::cards::card("ST22-TOKEN01").expect("ST22-TOKEN01 registered");
        let maid = crate::cards::card("ST22-06").expect("ST22-06 registered");
        Registry::new(vec![
            &CARD, token, maid, &SRC5Y, &ATTACKER, &TGT, &OPT_ONMYO, &FILLER,
        ])
    }

    fn drive_to_idle(e: &mut Engine<'_>, mut r: StepResult) {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
    }

    #[test]
    fn icons_alias_and_special_line() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(
            CARD.properties.contains(&Property::Alliance),
            "printed ＜Alliance＞"
        );
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        // §2-3-1-4: "ACE" is a suffix — the §2-3-1-2 [Sakuyamon] exact-name references hit it.
        assert!(crate::test_name_is(&CARD, "サクヤモン"));
        assert!(!crate::test_name_is(&CARD, "サクヤモン：巫女モード"));
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, the defender
    // digivolves their yellow Lv.5 into the ACE for cost 0 (the printed line's requirements
    // still bind, only the cost is waived).
    #[test]
    fn blast_counter_digivolves_from_hand_during_an_attack() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        let mut src = stack_of(2, &["T-SRC5Y"]);
        src.suspended = true; // attackable
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST22-05".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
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
        // Then its ＜Blast Digivolve＞ source pick.
        let r = e.answer_choice(Answer::Iids(vec![2]));
        drive_to_idle(&mut e, r); // decline the [When Digivolving] token/option gates
        let c = e.committed();
        let inst = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["T-SRC5Y", "ST22-05"],
            "blast-digivolved into the ACE for free"
        );
        assert_eq!(c.memory, 5, "§16-26: no cost paid");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker lost the battle against the 11000 ACE"
        );
    }

    // The [Special Digivolution Condition]: a field Sakuyamon: Maid Mode (ST22-06) digivolves
    // INTO this ACE for cost 1 — the only line a Lv.6 source can match.
    #[test]
    fn maid_mode_digivolves_into_ace_for_cost_1() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST22-06"]));
        g.players[0].hand = vec!["ST22-05".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        drive_to_idle(&mut e, r); // decline the triple box's gates
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(inst.stack(), vec!["ST22-06", "ST22-05"]);
        assert_eq!(c.memory, 4, "the special line cost 1 was paid (5 → 4)");
    }

    // [On Play] half of the triple box: the token enters as a yellow 6000-DP ＜Blocker＞
    // ("ST22-TOKEN01"); "Then" the free Option use runs independently (here: from the hand,
    // paying nothing).
    #[test]
    fn play_creates_pipe_fox_token_then_uses_free_option() {
        for (play_token, use_option) in [(true, true), (false, true), (true, false)] {
            let reg = registry();
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].hand = vec!["ST22-05".into(), "T-ONMYO".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().expect("gate").prompt.label.as_ref(),
                Some(TOKEN_GATE.text())
            );
            assert_eq!(
                e.answer_choice(Answer::Bool(play_token)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().expect("gate").prompt.label.as_ref(),
                Some(OPTION_PICK.text()),
                "the 'Then' half is offered independently"
            );
            assert_eq!(
                e.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("ST22-TOKEN01")),
                play_token,
                "the token step is complete before the Option gate"
            );
            let r = if use_option {
                e.answer_choice(Answer::Indices(vec![0]))
            } else {
                e.answer_choice(Answer::Indices(vec![]))
            };
            drive_to_idle(&mut e, r);
            let c = e.committed();
            if play_token {
                let token = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(|x| x.as_str()) == Some("ST22-TOKEN01"))
                    .expect("the [Pipe Fox] token entered");
                assert!(
                    crate::has_keyword(c, &reg, token.iid, Property::Blocker),
                    "the token has ＜Blocker＞"
                );
                assert_eq!(crate::effective_dp(c, &reg, token.iid), 6000);
            }
            assert_eq!(
                c.memory, 4,
                "only the play cost 6 was paid — the Option use was free"
            );
            assert_eq!(
                c.players[0].trash.iter().any(|x| x == "T-ONMYO"),
                use_option,
                "§9-1-5: the used Option is trashed"
            );
            assert_eq!(c.players[0].hand.len(), 1);
            assert_eq!(
                c.players[0].deck.len(),
                if use_option { 1 } else { 2 },
                "only accepted use draws"
            );
        }
    }

    // N5 OPT: digivolving fires the box (token played); an ATTACK the same turn must NOT
    // offer the box again — one printed box = one §15-14-1 key across all three timings.
    #[test]
    fn triple_timing_opt_digivolve_then_attack_fires_once() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-SRC5Y"]));
        g.players[0].hand = vec!["ST22-05".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut tgt = stack_of(2, &["T-TGT"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Take the token, decline everything else.
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let take = d.prompt.label.as_ref() == Some(TOKEN_GATE.text());
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(take)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let tokens = |g: &Game| {
            g.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(|x| x.as_str()) == Some("ST22-TOKEN01"))
                .count()
        };
        assert_eq!(
            tokens(e.committed()),
            1,
            "the digivolve half played the token"
        );
        // Attack the same turn: the box's OPT is spent — the token gate must never reappear
        // (the ＜Alliance＞ engine gate may still ask; answer everything pessimistically).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(TOKEN_GATE.text()),
                "the [When Attacking] half must not re-offer the spent OPT box"
            );
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(tokens(e.committed()), 1, "still exactly one token");
    }
}
