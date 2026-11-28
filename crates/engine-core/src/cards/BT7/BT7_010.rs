//! BT7-010 Tuskmon（タスクモン） — Red Digimon, Lv.4, DP 5000, play cost 4, Champion, [Dinosaur], Virus.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [When Digivolving] 1 of your Digimon gets +2000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]`: a mandatory labeled pick of 1 of YOUR Digimon (any — including this one) →
//! +2000 DP this turn. Skipped only if you somehow control no Digimon (impossible right after a
//! digivolve, since this Digimon itself is a candidate — but the pick handles an empty set safely).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_010::DP_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-010",
    name: "タスクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] 1 of your Digimon gets +2000 DP for the turn.",
            "【進化時】このターンの間、自分のデジモン1体のDPを+2000する。",
            "【進化時】此回合內，我方1隻數碼寶貝的DP值+2000。",
            "【进化时】本回合中，我方1只数码宝贝的DP+2000。",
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

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a Lv.3 into Tuskmon, then buff an ALLY +2000 DP for the turn.
    #[test]
    fn when_digivolving_buffs_a_friendly() {
        let reg = Registry::new(vec![&CARD, &BASE, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // the digivolve source
        g.players[0].battle.push(stack_of(2, &["T-ALLY"])); // the buff target
        g.players[0].hand = vec!["BT7-010".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2) && options.contains(&1),
                        "both friendlies eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            3000 + 2000,
            "ally +2000"
        );
    }

    // The +2000 may target Tuskmon itself.
    #[test]
    fn may_buff_self() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT7-010".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Tuskmon base 5000 + 2000 self-buff.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            5000 + 2000,
            "self +2000"
        );
    }
}
