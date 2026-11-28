//! BT1-055 Angemon（エンジェモン） — Yellow Lv.4 Digimon, DP 3000, play cost 5, Champion, [Angel], Vaccine.
//! Digivolve: Lv.3 Yellow: Cost 2.
//! Effect: [On Play] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_055::DEBUFF_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-055",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::ANGEL],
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
            "[On Play] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【登場時】このターンの間、相手のデジモン1体のDPを-3000する。",
            "【登場時】此回合內，對方1隻數碼寶貝的DP值-3000。",
            "【登场时】本回合中，对方1只数码宝贝的DP-3000。",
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_debuffs_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT1-055".into()];
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(effective_dp(e.committed(), &reg, 10), 2000); // 5000 - 3000
    }
}
