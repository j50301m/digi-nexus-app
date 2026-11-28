//! BT17-064 Pipismon（ピピスモン） — Digimon / Purple·Blue / Lv.4 / DP 5000 / play 5 / Armor Form / Free / [Mutant].
//! Digivolve: Purple·Blue Lv.3: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] [Patamon]: Cost 2
//!   ＜Armor Purge＞
//!   [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.
//!   [Your Turn] When this Digimon attacks an opponent's Digimon with no digivolution cards, delete
//!     that Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2816 — the target must have no digivolution cards at attack declaration.
//!   Patamon discarding the last card later does not make the deletion effect trigger.
//!
//! References: §16-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_064::TRASH_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: target,
        count: Declared::Fixed(2),
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking {
        target: AttackTarget::Digimon(tgt),
        ..
    } = &ctx.event
    else {
        return false;
    };
    let tgt = tgt.clone();
    let Some((p, ix)) = find_instance(ctx.game, tgt) else {
        return false;
    };
    if p != 1 - ctx.controller {
        return false;
    }
    let Some(inst) = ctx.game.battle(p).nth(ix) else {
        return false;
    };
    inst.digivolution_len() == 0
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Digimon(tgt),
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: tgt }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-064",
    name: "ピピスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Patamon]: Cost 2 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("パタモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::ArmorPurge],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.",
                "【進化時】相手のデジモン1体の進化元を下から2枚破棄する。",
                "【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。",
                "【进化时】丢弃对方1只数码宝贝最下方的2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon attacks an opponent's Digimon with no digivolution cards, delete that Digimon.",
                "【自分のターン】このデジモンが進化元を持たない相手のデジモンにアタックしたとき、そのデジモンを消滅させる。",
                "【我方回合】此數碼寶貝攻擊對方未持有進化元的數碼寶貝時，消滅該數碼寶貝。",
                "【我方的回合】当此数码宝贝攻击对方没有进化源的数码宝贝时，消灭该数码宝贝。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PATAMON: CardDef = CardDef {
        number: "T-PAT",
        name: "パタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash the bottom 2 digivolution cards of an opponent Digimon (keep the top).
    #[test]
    fn when_digivolving_trashes_bottom_two() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &OPP, &UNDER, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S3"])); // Lv3 source
        g.players[0].hand = vec!["BT17-064".into()];
        g.players[0].deck = vec!["T-S3".into(); 5];
        // Opponent Digimon with 2 under-cards + top.
        g.players[1]
            .battle
            .push(inst(10, &["T-UND", "T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP".to_string()],
            "the bottom 2 digivolution cards were trashed (top kept)"
        );
    }

    // [Your Turn] attack vs an opponent Digimon with NO digivolution cards → delete it.
    #[test]
    fn attacking_no_digivolution_deletes_target() {
        let reg = Registry::new(vec![&CARD, &OPP, &PATAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        // Pipismon (with a Patamon under, big DP so it survives the battle) attacks.
        g.players[0].battle.push(inst(1, &["T-PAT", "BT17-064"]));
        // Opponent Digimon with NO digivolution cards (suspended so it's attackable).
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the no-digivolution-card target was deleted by the [Your Turn] effect"
        );
    }

    // [Your Turn] attack vs an opponent Digimon WITH digivolution cards → no delete (from the effect).
    #[test]
    fn attacking_with_digivolution_no_effect_delete() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &PATAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        // Make Pipismon weak so it loses the battle if it happens — but the target has high DP and a
        // digivolution card, so the effect must NOT fire (and we assert the target survives the effect).
        g.players[0].battle.push(inst(1, &["T-PAT", "BT17-064"]));
        let mut opp = inst(10, &["T-UND", "T-OPP"]); // has 1 digivolution card
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // The [Your Turn] effect did not delete (target had a digivolution card). The battle itself
        // (DP 5000 vs 7000) would delete Pipismon, not the target — so the target survives.
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "target with a digivolution card was not deleted by the effect"
        );
    }
}
