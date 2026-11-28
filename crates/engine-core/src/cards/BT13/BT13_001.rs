//! BT13-001 Pinamon（ピナモン） — digi-egg / red / Lv.2 / DP — / play — / In-Training / — / [Bird].
//! Digivolve: (none).
//! Effect: (none)
//! Inherited: 【消滅時】DP2000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_001::DELETE_PICK;

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(2000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT13-001",
    name: "ピナモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BIRD],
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
            "[On Deletion] Delete 1 of your opponent's Digimon with 2000 DP or less.",
            "【消滅時】DP2000以下の相手のデジモン1体を消滅させる。",
            "【消滅時】消滅對方1隻DP值2000以下的數碼寶貝。",
            "【消灭时】消灭对方1只DP不高于2000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Deletion]: when the host carrying Pinamon is deleted in battle, delete 1 opp ≤2000.
    #[test]
    fn on_deletion_deletes_opponent_le_2000() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks p0's host)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        // p0's host with Pinamon as a digivolution card, suspended so it can be attacked.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-001", "T-HOST"], true));
        // p1's attacker (6000) + a small 2000 Digimon to be deleted by the trigger.
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        g.players[1].battle.push(stack_of(3, &["T-SML"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted in battle"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the 2000 opp Digimon deleted"
        );
    }
}
