//! EX3-059 DarkTyrannomon（ダークティラノモン） — Purple/Green Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dinosaur],
//! Virus, rarity C.
//! Digivolve: Purple/Green Lv.3, cost 2 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: (none)
//! Inherited: [On Deletion] Suspend 1 of your opponent's Digimon.
//! Security: (none)
//!
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`, `When::OnDeletion` self-trigger): a MANDATORY
//!   single pick of 1 opponent Digimon → `Op::Suspend`. No opponent Digimon ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_059::SUSPEND_PICK;

fn on_deletion_suspend(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX3-059",
    name: "ダークティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Suspend 1 of your opponent's Digimon.",
            "【消滅時】相手のデジモン1体をレストさせる。",
            "【消滅時】使對方1隻數碼寶貝休息。",
            "【消灭时】将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_suspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Digimon buried above DarkTyrannomon (carries the inherited box). Suspended in the test so it
    // is attackable; DP 5000 so a 15000 attacker deletes it in battle.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VIC",
        name: "Victimmon",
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

    // Inherited [On Deletion]: the carrier stack (HOST top, DarkTyrannomon buried) is deleted in
    // battle on p1's turn → the inherited box suspends 1 of p1's Digimon.
    #[test]
    fn inherited_on_deletion_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &BIG, &VICTIM]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's stack in battle
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // HOST top over DarkTyrannomon (EX3-059) as its digivolution card; suspended ⇒ attackable.
        g.players[0]
            .battle
            .push(inst(1, &["EX3-059", "T-HOST"], true));
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        g.players[1].battle.push(inst(11, &["T-VIC"], false)); // the suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier stack was deleted"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "the inherited [On Deletion] suspended an opponent's Digimon"
        );
    }
}
