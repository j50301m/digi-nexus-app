//! BT18-008 Goblimon（ゴブリモン） — digimon / red / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Demon].
//! Digivolve: colors red; cost 0; level 2.
//! Effect: 【登場時】DP2000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_008::DELETE_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(2000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-008",
    name: "ゴブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Delete 1 of your opponent's Digimon with 2000 DP or less.",
            "【登場時】DP2000以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻DP值2000以下的數碼寶貝。",
            "【登场时】消灭对方1只DP不高于2000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000), // ≤2000 (eligible)
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000), // >2000 (not eligible)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: delete the ≤2000 foe; the >2000 one survives.
    #[test]
    fn on_play_deletes_le_2000() {
        let reg = Registry::new(vec![&CARD, &WEAK_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-008".into()];
        g.players[1].battle.push(inst(10, &["T-WF"]));
        g.players[1].battle.push(inst(11, &["T-BF"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤2000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤2000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >2000 foe survives"
        );
    }
}
