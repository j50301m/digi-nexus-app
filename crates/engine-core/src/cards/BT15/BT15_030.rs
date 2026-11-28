//! BT15-030 Pukumon（プクモン） — Digimon / Blue / Lv.6 / DP 10000 / play 10 / digivolve Blue 3 from Lv.5
//! Traits: Mutant · Form Mega · Attribute Virus
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [On Deletion] Trash the top 2 digivolution cards of all of your opponent's Digimon.
//!     Then, return 1 of your opponent's Digimon with no digivolution cards to the bottom of the deck.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_030::BOUNCE_PICK;

fn on_play_or_deletion(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::TrashDigivolution(DigivolutionTrash::Top {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: 2,
    })
    .into_ops();
    if ops.is_empty() {
        // Nothing to trash ⇒ the bounce reads the board as it stands.
        return bounce_one_bare(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        bounce_one_bare(ctx)
    }))
}

/// "Then, return 1 of your opponent's Digimon with NO digivolution cards to the bottom of the
/// deck." — the candidates are read on the board as it stands when this step resolves.
fn bounce_one_bare(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &BOUNCE_PICK)?
            .first()
        {
            Some(victim) => Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: victim.clone(),
                top: false,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-030",
    name: "プクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [On Deletion]",
            "【登場時】【消滅時】",
            "【登場時】【消滅時】",
            "【登场时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [On Deletion] Trash the top 2 digivolution cards of all of your opponent's Digimon. Then, return 1 of your opponent's Digimon with no digivolution cards to the bottom of the deck.",
            "【登場時】【消滅時】相手のデジモン全ての進化元を上から2枚破棄する。その後、進化元を持たない相手のデジモン1体をデッキの下に戻す。",
            "【登場時】【消滅時】從最上面廢除對方全數數碼寶貝的進化元卡2張。之後，將對方1隻未持有進化元的數碼寶貝放回卡組下面。",
            "【登场时】【消灭时】丢弃对方所有数码宝贝最上方的2张进化源。此后，将对方1只没有进化源的数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-030"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [On Play]: trash top 2 dv of all opp Digimon; one is left with 0 dv → bounce it to deck bottom.
    #[test]
    fn trashes_top_two_of_all_then_bounces_no_dv() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-030".into()];
        // iid 20: 2 dv cards → trashed to 0 (bounce candidate). iid 21: 3 dv cards → 1 left (not a cand).
        g.players[1]
            .battle
            .push(inst(20, &["T-UND", "T-UND", "T-OPP"]));
        g.players[1]
            .battle
            .push(inst(21, &["T-UND", "T-UND", "T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut bounce_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    bounce_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Only iid 20 (0 dv after trash) is a bounce candidate, not iid 21 (still 1 dv).
        assert!(
            bounce_opts
                .as_ref()
                .is_some_and(|o| o.contains(&20) && !o.contains(&21)),
            "only the post-trash 0-dv Digimon is offered"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 0-dv Digimon was bounced"
        );
        assert!(
            c.players[1].deck.first().map(|card| card.as_str()) == Some("T-OPP"),
            "returned to the deck bottom"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .unwrap()
                .stack(),
            vec!["T-UND".to_string(), "T-OPP".to_string()],
            "iid 21 kept 1 dv card (trashed only the top 2)"
        );
    }

    // The mass trash is BLOCKED on iid 20 (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it still holds its 2 dv cards when the bounce
    // resolves. The continuation reads the real board: only the genuinely bare iid 21 is offered
    // (a pre-op "2 − 2 = 0" prediction would have offered the shielded iid 20 too).
    #[test]
    fn blocked_trash_leaves_the_target_out_of_the_bounce_pool() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-030".into()];
        let mut shielded = inst(20, &["T-UND", "T-UND", "T-OPP"]); // 2 dv cards
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(21, &["T-OPP"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut bounce_opts: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    bounce_opts = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            bounce_opts,
            Some(vec![21]),
            "only the genuinely bare Digimon is a bounce candidate"
        );
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the shielded Digimon was not bounced");
        assert_eq!(
            shielded.stack().len(),
            3,
            "the trash was blocked — both dv cards remain"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the bare Digimon was bounced"
        );
    }

    static KILLER: CardDef = CardDef {
        number: "T-KILL30",
        name: "Killmon30",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // [On Deletion]: same trash-top-2-of-all-then-bounce effect, fired via Pukumon's own deletion.
    #[test]
    fn on_deletion_trashes_top_two_of_all_then_bounces_no_dv() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack and delete Pukumon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-030"]));
        g.players[0].battle[0].suspended = true;
        g.players[1].battle.push(inst(20, &["T-KILL30"]));
        // Pukumon's controller is p0, so its OPPONENT is p1 — the trash/bounce hits p1's Digimon.
        g.players[1]
            .battle
            .push(inst(21, &["T-UND", "T-UND", "T-OPP"])); // 2 dv → 0 after trash (bounce cand)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![21])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the [On Deletion] box bounced the post-trash 0-dv Digimon"
        );
    }
}
