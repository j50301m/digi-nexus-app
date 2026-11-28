//! BT2-100 Puppet Pummel（ブリットハンマー） — Green Option, play cost 3.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then 1 of your Digimon gets +2000 DP for the
//!         turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [Main] (`When::Main`, `ActiveAt::Hand`): a labeled mandatory suspend of 1 opponent Digimon, then a
//! labeled "1 of your Digimon" +2000 DP for the turn (`Op::ModifyDp`, `Duration::ThisTurn`). Each
//! clause is skipped when its side has no candidate (§1-3-2 do-what-you-can). No [Security] effect
//! (the printed Option carries none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_100::DP_PICK;
use crate::decision::prompt::catalog::bt2_100::SUSPEND_PICK;

fn main_effect(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| buff_own(ctx),
        ));
    }
    buff_own(ctx)
}

fn buff_own(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-100",
    name: "ブリットハンマー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[EffectText {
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
            "[Main] Suspend 1 of your opponent's Digimon. Then 1 of your Digimon gets +2000 DP for the turn.",
            "【メイン】相手のデジモン1体をレストさせる。その後、このターンの間、自分のデジモン1体のDPを+2000する。",
            "【主要】使對方1隻數碼寶貝休息。之後，在這個回合，我方1隻數碼寶貝的DP值+2000。",
            "【主要】将对方的1只数码宝贝转换为休息状态。此后，本回合中，我方1只数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_effect(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn suspends_foe_then_buffs_own() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT2-100".into()];
        g.players[0].battle.push(inst(1, &["T-MINE"]));
        g.players[1].battle.push(inst(2, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![2])); // suspend the foe
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(
            e.game().players[1].battle[0].suspended,
            "the opponent is suspended before the DP question"
        );
        r = e.answer_choice(Answer::Iids(vec![1])); // +2000 to own Digimon
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000); // 4000 + 2000
    }
}
