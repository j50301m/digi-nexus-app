//! BT16-026 Vikemon ACE（ヴァイクモンACE） — Digimon / Blue,Black / Lv.6 / DP 12000 / play 7 / Mega / Free / [Beastkin].
//! Digivolve: Blue,Black Lv.5: Cost 4 (a 2-color card = two single-color OR lines).
//! Special Digivolution Condition: [Digivolve] [Shakkoumon]/[Zudomon]: Cost 3.
//! Effect: {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, none of
//!           their Digimon with 1 or fewer digivolution cards can suspend until the end of their turn.
//!         [When Attacking] Delete 1 of your opponent's Digimon with 1 or fewer digivolution cards.
//!         [Special Rule] ＜Overflow (-4)＞.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26): blast a legal source into THIS ACE free.
//!
//! References: §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_026::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_026::DELETE_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT16-026");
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

/// "None of their Digimon with 1 or fewer digivolution cards can suspend until the end of their
/// turn" — read off the LIVE board. This used to predict the target's post-＜De-Digivolve＞
/// count by re-implementing §16-12's peel; the peel is now a player DECLARATION (1..2), so no
/// prediction can be right. The clause runs as step 2 of an [`Outcome::then_sequence`], on the post-op board.
fn restrict_low_stack_opponents(ctx: &Ctx) -> Outcome {
    Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        max_level: None,
        suspended: None,
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Suspend),
        max_digivolution_cards: Some(1),
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }])
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "＜De-Digivolve 2＞ 1 of your opponent's Digimon" — mandatory pick when a target exists.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        // No target at all: the ＜De-Digivolve＞ is a non-event, so the "Then" clause reads the
        // board as it stands (an empty step 1 is not a legal `Outcome::then_sequence`).
        return Ok(restrict_low_stack_opponents(ctx));
    };
    // Two-step: how many digivolution cards the target ends up with is the
    // DECLARED peel's business, not this card's to forecast — read it after the op.
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: target,
            max: 2,
        }],
        |ctx, _applied| Ok(restrict_low_stack_opponents(ctx)),
    ))
}

/// `[When Attacking]`: delete 1 opponent Digimon with ≤1 digivolution cards.
fn when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_digivolution_cards(1),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-026",
    name: "ヴァイクモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Shakkoumon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("シャッコウモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Zudomon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ズドモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    also_named: &["ヴァイクモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手札］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手札］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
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
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, none of their Digimon with 1 or fewer digivolution cards can suspend until the end of their turn.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、相手のターン終了まで、進化元の枚数が1枚以下の相手のデジモン全てはレストできない。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，在對方回合結束前，對方全體進化元卡張數在1張以下的數碼寶貝無法休息。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，直到对方的回合结束为止，对方所有进化源张数不多于1张的数码宝贝无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 1 or fewer digivolution cards.",
                "【アタック時】進化元の枚数が1枚以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻進化元卡張數在1張以下的數碼寶貝。",
                "【攻击时】消灭对方1只进化源张数不多于1张的数码宝贝。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_and_ace_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-026"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "ヴァイクモン"));
    }

    // [When Digivolving]: ＜De-Digivolve 2＞ a 2-dv-card opponent (Lv5/Lv4/Lv3 → Lv3, 0 dv cards after),
    // then it (now ≤1) + any other ≤1-dv opponent get the can't-suspend restriction.
    #[test]
    fn dedigivolve_then_restrict_suspend_on_le1() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LV5, &LV4, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-LV5"], false)); // blast/digivolve source (Lv.5)
        g.players[0].hand = vec!["BT16-026".into()];
        g.players[0].deck = vec!["T-LV5".into()]; // §8-1-3 draw
        // Opp target with 2 dv-cards: stack Lv3, Lv4, Lv5(top). De-Digivolve 2 → trash Lv5 then Lv4,
        // leaving Lv3 top (stops), 0 dv-cards after.
        g.players[1]
            .battle
            .push(inst(10, &["T-LV3", "T-LV4", "T-LV5"], false));
        // A second opponent with 3 dv-cards (Lv3,Lv4,Lv5,Lv5 top) → NOT a de-dig target, has >1 → not
        // restricted.
        g.players[1]
            .battle
            .push(inst(11, &["T-LV3", "T-LV4", "T-LV5", "T-LV5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // De-Digivolve the 2-dv target
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 10 de-digivolved down to its Lv.3 base (0 dv-cards), and restricted from suspending.
        let i10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target on field");
        assert_eq!(
            i10.stack(),
            vec!["T-LV3"],
            "de-digivolved to Lv.3 base (0 dv-cards)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the de-digivolved target (now ≤1) can't suspend"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the >1-dv opponent is not restricted"
        );
    }

    // The "Then, none of their Digimon with ≤1 digivolution cards can suspend" clause is
    // read on the POST-peel board, not on a forecast. Declaring 1 of the printed 2 leaves the
    // target with 2 digivolution cards, so it must NOT be restricted — the old
    // `predicted_dv_count_after_dedigivolve(ctx, iid, 2)` walk assumed both peels and restricted it.
    #[test]
    fn declaring_fewer_peels_leaves_the_target_unrestricted() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LV5, &LV4, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-LV5"], false));
        g.players[0].hand = vec!["BT16-026".into()];
        g.players[0].deck = vec!["T-LV5".into()];
        // 3 digivolution cards: declaring 1 leaves 2 (> 1), declaring 2 would leave 1 (≤ 1).
        g.players[1]
            .battle
            .push(inst(10, &["T-LV3", "T-LV4", "T-LV5", "T-LV5"], false));
        g.players[1].battle.push(inst(11, &["T-LV4"], false)); // 0 dv cards — always restricted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // §16-12: declare the MINIMUM of the 1..2 range.
                DecisionKind::ChooseNumber { min, .. } => e.answer_choice(Answer::Number(min)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let i10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target on field");
        assert_eq!(
            i10.stack(),
            vec!["T-LV3", "T-LV4", "T-LV5"],
            "only the declared 1 card came off"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "2 digivolution cards left — the clause reads the board, not a forecast"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the 0-dv opponent is still restricted"
        );
    }

    // [When Attacking]: delete 1 opponent with ≤1 dv cards (the 0-dv one), leaving the 2-dv one.
    #[test]
    fn when_attacking_deletes_le1_dv() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-026"], false)); // attacker
        g.players[1].battle.push(inst(10, &["T-LV4"], false)); // 0 dv-cards (≤1)
        g.players[1]
            .battle
            .push(inst(11, &["T-LV3", "T-LV4", "T-LV5"], false)); // 2 dv-cards (>1)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤1-dv opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >1-dv opponent survives"
        );
    }

    // box0 {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks the player, Vikemon ACE
    // blast-digivolves out of hand onto a matching source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LV3]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-026".into()];
        g.players[0].security = vec![SecCard::down("T-LV3".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-LV3"], false));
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
                Answer::Iids(vec![1]),  // take the blast in the counter window
                Answer::Iids(vec![20]), // the resulting [When Digivolving] De-Digivolve is mandatory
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
            Some("BT16-026"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
        let _ = e.act(Action::Pass);
        assert_eq!(e.game().turn, 0);
        assert!(
            !crate::collect_modifiers(e.game(), &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "a counter-created aura ends with that opponent's current turn"
        );
    }

    // box1 [On Play]: playing Vikemon ACE from hand also ＜De-Digivolve 2＞s an opponent and restricts.
    #[test]
    fn on_play_dedigivolve_then_restrict_suspend_on_le1() {
        let reg = Registry::new(vec![&CARD, &LV5, &LV4, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT16-026".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-LV3", "T-LV4", "T-LV5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let i10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target on field");
        assert_eq!(
            i10.stack(),
            vec!["T-LV3"],
            "de-digivolved to Lv.3 base (0 dv-cards)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the de-digivolved target (now ≤1) can't suspend"
        );
    }
    #[test]
    fn period_source_count_gate_changes_after_under_moves() {
        static DRIVER: CardDef = CardDef {
            number: "T-STACK89",
            name: "Stack driver",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let op = if ctx
                            .game
                            .instance(&ctx.game.test_reference(10))
                            .is_some_and(|i| i.digivolution_len() == 2)
                        {
                            crate::OpData::TrashDigivolutionAt {
                                iid: ctx.game.test_reference(10),
                                stack_indices: vec![0]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            ctx.game.test_reference(10),
                                            position,
                                        )
                                    })
                                    .collect(),
                                count: None,
                            }
                        } else {
                            crate::OpData::PlaceHandCardUnderAsDigivolution {
                                host: ctx.game.test_reference(10),
                                hand_index: 0,
                                bottom: true,
                            }
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            op,
                            crate::OpData::Suspend {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV3, &LV4, &LV5, &DRIVER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[DRIVER.number], false));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(
            10,
            &[LV3.number, LV4.number, LV5.number, LV5.number],
            false,
        ));
        g.players[1].hand = vec![LV3.number.into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Number(1)],
        );
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert_eq!(e.game().players[1].battle[0].stack().len(), 2);
        assert!(
            !e.game().players[1].battle[0].suspended,
            "the new one-source recipient cannot suspend"
        );
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert_eq!(e.game().players[1].battle[0].stack().len(), 3);
        assert!(
            e.game().players[1].battle[0].suspended,
            "adding a second source releases the same recipient"
        );
    }
}
