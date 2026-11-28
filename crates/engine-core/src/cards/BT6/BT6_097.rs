//! BT6-097 Howling Memory Boost!（ハウリング・メモリーブースト！！） — Blue Option, play cost 3.
//! Effect: [Main] Trash up to 2 digivolution cards from the bottom of 1 of your opponent's Digimon.
//!         Then, 1 of your opponent's Digimon with no digivolution cards can't attack or block until
//!         the end of your opponent's next turn. Then, place this card in your battle area.
//!         [Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Gain 2 memory.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! References: Q1483, Q1484, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_097::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt6_097::TRASH_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    // (1) "Trash up to 2 digivolution cards from the bottom of 1 of your opponent's Digimon."
    let opp_iids = ctx.all_digimons(Filter::opponent_digimon());
    if opp_iids.is_empty() {
        return restrict_one_bare_then_place(ctx); // nothing to trash: the rest still happens
    }
    let Some(t) = ctx
        .pick_from_iids_prompt(opp_iids, 1, 1, &TRASH_PICK)?
        .into_iter()
        .next()
    else {
        return restrict_one_bare_then_place(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: t,
            count: Declared::Fixed(2),
        }],
        |ctx, _applied| restrict_one_bare_then_place(ctx),
    ))
}

/// (2) "Then, 1 of your opponent's Digimon with no digivolution cards can't attack or block until
/// the end of your opponent's next turn" — the candidates are read on the board as it stands when
/// this step resolves (Q1484: any opponent Digimon, the trash target included when the trim really
/// bared it) — then (3) "Then, place this card in your battle area."
fn restrict_one_bare_then_place(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let candidates = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if let Some(t) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid: t.clone(),
            restriction: Restriction::Attack,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        });
        ops.push(Op::Restrict {
            iid: t,
            restriction: Restriction::Block,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

use crate::decision::prompt::catalog::bt6_097::DELAY_GATE;

const DELAY_GAIN_TWO_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-097",
    name: "ハウリング・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash up to 2 digivolution cards from the bottom of 1 of your opponent's Digimon. Then, 1 of your opponent's Digimon with no digivolution cards can't attack or block until the end of your opponent's next turn. Then, place this card in your battle area.",
                "【メイン】相手のデジモン1体の進化元を、下から2枚破棄する。その後、次の相手のターン終了時まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。その後、このカードをバトルエリアに置く。",
                "【主要】從最下面廢除對方1隻數碼寶貝的進化元2張。之後，在下一個對方回合結束前，對方1隻沒有進化元的數碼寶貝不能攻擊和格擋。之後，將此卡片放置在戰鬥區。",
                "【主要】丢弃对方1只数码宝贝最下方的2张进化源。此后，直到下个对方的回合结束时为止，对方1只没有进化源的数码宝贝无法进行攻击和阻挡。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.)・Gain 2 memory.",
                "【メイン】≪ディレイ≫（バトルエリアのこのカードを破棄することで、以下の効果を発揮する。この効果はこのカードを置いたターンには発揮できない）・メモリーを+2する。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】≪延迟≫（可从战斗区中丢弃此卡牌，并发动以下效果。此效果不能在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_GAIN_TWO_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A BLUE Digimon on the user's field satisfies the §4-22 colour requirement for this Blue Option.
    static USER_BLUE: CardDef = CardDef {
        number: "T-UBLU",
        name: "Userbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash 2 bottom digivolution cards of an opp with exactly 2 → it ends at 0 → then it can
    // be restricted; finally the Option is placed in the battle area.
    #[test]
    fn main_trashes_then_restricts_then_places() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER, &USER_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-097".into()];
        g.players[0].battle.push(stack_of(1, &["T-UBLU"])); // §4-22: a blue Digimon to use the blue Option
        g.players[1]
            .battle
            .push(stack_of(5, &["T-U", "T-U", "T-OPP"])); // 2 under-cards → trimmed to 0
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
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
                // both the trash-target pick and the restrict pick offer iid 5 (the only opp Digimon,
                // predicted to 0 after the trim).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let t = c.players[1].battle.iter().find(|i| i.iid == 5).unwrap();
        assert_eq!(
            t.stack(),
            vec!["T-OPP".to_string()],
            "2 bottom digivolution cards trashed"
        );
        let mods = crate::collect_modifiers(c, &reg, 5);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-097")),
            "the Option was placed in the battle area"
        );
    }

    // The trash target is shielded (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it keeps its 2 digivolution cards when the
    // "Then" clause resolves. The continuation reads the real board: only the genuinely bare
    // Digimon is offered for the attack/block restriction; the Option is still placed.
    #[test]
    fn blocked_trash_leaves_the_target_out_of_the_restrict_pool() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER, &USER_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-097".into()];
        g.players[0].battle.push(stack_of(1, &["T-UBLU"]));
        let mut shielded = stack_of(5, &["T-U", "T-U", "T-OPP"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(stack_of(6, &["T-OPP"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut restrict_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label == Some(TRASH_PICK.text().clone()) =>
                {
                    e.answer_choice(Answer::Iids(vec![5])) // trash the shielded one's cards
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    restrict_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let t = c.players[1].battle.iter().find(|i| i.iid == 5).unwrap();
        assert_eq!(
            t.stack().len(),
            3,
            "the trash was blocked — both digivolution cards remain"
        );
        assert_eq!(
            restrict_options,
            Some(vec![6]),
            "only the genuinely bare Digimon was offered"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 5)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the shielded one was not restricted"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 6).contains(&Modifier::Restrict(Restriction::Attack)),
            "the bare one can't attack"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-097")),
            "the Option was still placed in the battle area"
        );
    }

    // ＜Delay＞: a placed Option (prior turn) → trash it, gain 2.
    #[test]
    fn delay_trashes_and_gains_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-097"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // the ＜Delay＞ gate
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "trashed by ＜Delay＞"
        );
        assert_eq!(c.memory, 2, "gained 2 memory");
    }

    // [Security]: place the Option in the owner's battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-OPP"]));
        g.players[0].security = vec!["BT6-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-097")),
            "placed in battle from security"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-097"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT6-097"));
        assert_eq!(c.memory, 0, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
