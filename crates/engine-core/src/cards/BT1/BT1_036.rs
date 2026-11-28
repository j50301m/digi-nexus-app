//! BT1-036 Garurumon（ガルルモン） — Blue Lv.4 Digimon, DP 5000, play cost 6, [Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! [On Play] Unsuspend 1 of your Digimon.
//! (No inherited / security effect.)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_036::UNSUSPEND_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "BT1-036",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[On Play] Unsuspend 1 of your Digimon.",
            "【登場時】自分のデジモン1体をアクティブにする。",
            "【登場時】將我方1隻數碼寶貝置為活動狀態。",
            "【登场时】将我方的1只数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PROMPT)?;
                Ok(Outcome::Sequence(
                    target
                        .into_iter()
                        .map(|iid| Op::Unsuspend { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The suspended ally the [On Play] is there to unsuspend.
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: the chosen suspended Digimon becomes unsuspended on the committed board.
    #[test]
    fn on_play_unsuspends_the_chosen_digimon() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Above the play cost, so paying it does not hand the turn over mid-effect.
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT1-036".into()];
        g.players[0].battle.push(inst(1, &["T-ALLY"], true));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        let ally = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the ally is still on the board");
        assert!(!ally.suspended, "the chosen Digimon was unsuspended");
    }
}
