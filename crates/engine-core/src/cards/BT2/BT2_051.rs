//! BT2-051 RustTyrannomon（ラストティラノモン） — Green Digimon, Lv.6, DP 11000, play cost 13, Ultimate, [Cyborg], Virus.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [Your Turn] When you have a green Tamer in play, this Digimon can attack your
//!         opponent's unsuspended Digimon.
//!         [Your Turn] When this Digimon deletes one of your opponent's Digimon in battle and
//!         survives, suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_051::SUSPEND_PICK;

// box1 [Your Turn] when you have a green Tamer in play → may attack unsuspended Digimon.
fn attack_unsuspended_with_green_tamer_condition(pctx: &PersistentCtx) -> bool {
    controls_green_tamer(pctx.game, pctx.registry, pctx.controller)
}

// box2 [Your Turn] When this deletes an opponent's Digimon in battle and survives, suspend 1 of
// your opponent's Digimon.
fn winning_suspend_opponent(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-051",
    name: "ラストティラノモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::CYBORG],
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
            "[Your Turn] When this Digimon deletes one of your opponent's Digimon in battle and survives, suspend 1 of your opponent's Digimon.",
            "【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、相手のデジモン1体をレストさせる。",
            "【我方回合】此數碼寶貝在對戰中只消滅對方的數碼寶貝時，使對方1隻數碼寶貝休息。",
            "【我方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| winning_suspend_opponent(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: attack_unsuspended_with_green_tamer_condition,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An UNSUSPENDED opponent Digimon (normally untargetable; box1 relaxes it).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GREEN_TAMER, &FOE])
    }

    // box1 + box2 together: with a green Tamer in play, RustTyrannomon may attack an UNSUSPENDED
    // opponent Digimon; deleting it in battle and surviving then suspends 1 opponent Digimon.
    #[test]
    fn attacks_unsuspended_then_suspends_on_win() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT2-051"], false)); // 11000
        g.players[0].battle.push(inst(2, &["T-GTAM"], false)); // the green Tamer
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // UNSUSPENDED 4000 target
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // a second to suspend on win
        let mut e = Engine::new(g, &reg);
        // Attack the unsuspended Digimon (legal only via box1's AttackUnsuspended permission).
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        // The win triggers box2's suspend pick.
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 foe was deleted"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "box2 suspended 1 opponent Digimon on the win"
        );
    }

    // box1 negative: WITHOUT a green Tamer, the unsuspended opponent Digimon is not a legal target.
    #[test]
    fn cannot_attack_unsuspended_without_green_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT2-051"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended — untargetable
        let mut e = Engine::new(g, &reg);
        // No green Tamer → the attack on the unsuspended Digimon is illegal (no-op, stays idle).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attack was illegal"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
    }
}
