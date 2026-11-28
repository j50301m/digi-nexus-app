//! BT5-011 Meramon（メラモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Flame], Data.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [When Digivolving] 1 of your other Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_011::DP_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::your_digimon().exclude(ctx.self_iid.clone()),
        false,
        &DP_PICK,
    )?;
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: 3000,
            duration: Duration::ThisTurn,
        }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-011",
    name: "メラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::FLAME],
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
            "[When Digivolving] 1 of your other Digimon gets +3000 DP for the turn.",
            "【進化時】このターンの間、他の自分のデジモン1体のDPを+3000する。",
            "【進化時】此回合內，我方1隻其他的數碼寶貝DP值+3000。",
            "【进化时】本回合中，我方另1只数码宝贝的DP+3000。",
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

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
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

    #[test]
    fn buffs_an_other_friendly_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE3, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["T-BASE3"])); // the digivolve target
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // the OTHER Digimon to buff
        g.players[0].hand = vec!["BT5-011".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&1),
                        "Meramon itself is excluded (\"other\")"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            8000,
            "5000 + 3000"
        );
    }

    #[test]
    fn no_op_with_no_other_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["T-BASE3"]));
        g.players[0].hand = vec!["BT5-011".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle, "no other Digimon → no pick, no-op");
    }
}
