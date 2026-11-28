//! EX1-012 Gomamon（ゴマモン） — Blue Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Sea Beast], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: [On Play] Trash 1 digivolution card from the bottom of 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_012::TRASH_PICK;

fn on_play_trash_bottom(ctx: &Ctx) -> RunResult {
    // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let targets: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: victim,
        count: Declared::Fixed(1),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-012",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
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
            "[On Play] Trash 1 digivolution card from the bottom of 1 of your opponent's Digimon.",
            "【登場時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【登場時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【登场时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_trash_bottom(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUN",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] trashes the opponent's bottom digivolution card; the top stays.
    #[test]
    fn on_play_trashes_opponent_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX1-012".into()];
        // opponent Digimon with stack [under, top]
        g.players[1].battle.push(inst(10, &["T-OUN", "T-OTP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the opponent Digimon WITH a digivolution card"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("survives");
        assert_eq!(opp.stack().len(), 1, "bottom digivolution card trashed");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OTP"),
            "top unchanged"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OUN".to_string()),
            "the under-card went to trash"
        );
    }

    // No opponent Digimon has a digivolution card → the [On Play] is a no-op (no pause).
    #[test]
    fn on_play_offers_a_bare_opponent_and_trashes_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX1-012".into()];
        g.players[1].battle.push(inst(10, &["T-OTP"])); // bare Digimon, no digivolution card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the bare Digimon is still offered (Q2007)"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle[0].stack().len(),
            1,
            "nothing to trash"
        );
    }
}
