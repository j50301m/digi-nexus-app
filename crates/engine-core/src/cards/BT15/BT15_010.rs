//! BT15-010 Akatorimon（アカトリモン） — digimon / red / Lv.4 / DP 5000 / play 4 / Champion / Data / [Giant Bird].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: 【自分のターン】［ターンに1回］自分のデジモンがプレイヤーにアタックしたとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_010::DELETE_PICK;

fn when_your_digimon_attacks_player(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing); // only an attack on a PLAYER
    };
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-010",
    name: "アカトリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your Digimon attacks a player, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【自分のターン】［ターンに1回］自分のデジモンがプレイヤーにアタックしたとき、DP3000以下の相手のデジモン1体を消滅させる。",
            "【我方回合】［每回合1次］我方數碼寶貝攻擊玩家時，消滅對方1隻DP值3000以下的數碼寶貝。",
            "【我方的回合】[每回合1次]当我方的数码宝贝攻击玩家时，消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenYouAttack,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_your_digimon_attacks_player(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3K: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5K: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn][OPT] when one of your Digimon attacks a player → delete an opp ≤3000; the 5000 survives.
    #[test]
    fn attack_on_player_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &ATK, &OPP3K, &OPP5K, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-010"], false)); // Akatorimon (reactor)
        g.players[0].battle.push(inst(2, &["T-ATK"], false)); // the attacker
        g.players[1].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-O3"], false)); // 3000 → deletable
        g.players[1].battle.push(inst(11, &["T-O5"], false)); // 5000 → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤3000 opponent offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤3000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "5000 opponent survives"
        );
    }

    // Attacking a DIGIMON (not a player) → the effect does NOT fire: a separate ≤3000 opponent on
    // the board survives (it would be deleted if the player-attack effect had triggered).
    #[test]
    fn attack_on_digimon_no_delete() {
        let reg = Registry::new(vec![&CARD, &ATK, &OPP3K, &OPP5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-010"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false)); // 5000 attacker
        g.players[1].battle.push(inst(10, &["T-O5"], true)); // 5000 suspended battle target (trade)
        g.players[1].battle.push(inst(11, &["T-O3"], false)); // a ≤3000 bystander
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤3000 bystander survives — the effect didn't fire (attack on a Digimon, not a player)"
        );
    }
}
