//! BT21-037 Lighdramon（ライドラモン） — Digimon / Blue·Green / Lv.4 / DP 6000 / play 6 / Armor Form / Free / [Beast].
//! Digivolve: Blue·Green Lv.3: Cost 3 (printed dual-colour → TWO single-colour OR lines, §4-24).
//! Effect: [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2
//!         ＜Piercing＞ ＜Armor Purge＞
//!         [When Digivolving] Suspend 1 of your opponent's Digimon. Then, this Digimon gets +2000 DP
//!           until your opponent's turn ends.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[Free]` ATTRIBUTE; Form = `Form::Armor`; carries the [Armor Form] trait.
//!
//! - effect `[When Digivolving]`: suspend 1 opponent Digimon (mandatory when one exists; empty board ⇒
//!   skipped), then +2000 DP to self until the opponent's turn ends (unconditional "Then").
//!
//! References: §16-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_037::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    // "Suspend 1 of your opponent's Digimon." — mandatory when a target exists.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // "Then, this Digimon gets +2000 DP until your opponent's turn ends." — unconditional.
    ops.push(Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: until_their_turn_end(ctx),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-037",
    name: "ライドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Veemon]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ブイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::Piercing, Property::ArmorPurge],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Suspend 1 of your opponent's Digimon. Then, this Digimon gets +2000 DP until your opponent's turn ends.",
            "【進化時】相手のデジモン1体をレストさせる。その後、相手のターン終了まで、このデジモンをDP+2000。",
            "【進化時】使對方1隻數碼寶貝休息。之後，在對方回合結束前，此數碼寶貝的DP值+2000。",
            "【进化时】将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: suspend an opponent Digimon, then this gets +2000 DP.
    #[test]
    fn digivolving_suspends_opp_and_buffs_self() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"])); // Veemon source
        g.players[0].hand = vec!["BT21-037".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Veemon source matches multiple digivolve lines → ChooseMode over distinct costs.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp suspended"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000 + 2000, "self +2000");
    }

    // No opponent Digimon → the suspend is skipped but the +2000 still applies.
    #[test]
    fn no_opp_still_buffs_self() {
        let reg = Registry::new(vec![&CARD, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        g.players[0].hand = vec!["BT21-037".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            6000 + 2000,
            "self +2000 with no opp"
        );
    }
}
