//! BT2-025 Ikkakumon（イッカクモン） — Blue Lv.4 Digimon, DP 3000, play cost 5, Champion, [Sea Beast], Sea Beast.
//! Digivolve: Lv.3 Blue, cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] Trash the top digivolution card of 1 of your opponent's Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_025::TRASH_PICK;

fn when_attacking_trash(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon": Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let cands: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid: target,
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-025",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::SEA_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash the top digivolution card of 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体の進化元を、上から1枚破棄する。",
            "【攻擊時】從最上面開始廢除對方1隻數碼寶貝的進化元卡1張。",
            "【攻击时】丢弃对方1只数码宝贝最上方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 blue top so Ikkakumon sits under it as an inherited card (its [When Attacking] live).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Attacking with the Ikkakumon-carrier trashes the top digivolution card of the chosen opponent.
    #[test]
    fn when_attacking_trashes_top_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-025", "T-TOP"])); // attacker (Ikkakumon inherited)
        g.players[1].battle.push(inst(10, &["T-EGG", "T-OPP"])); // has a digivolution card
        g.players[1].security = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target survives");
        assert_eq!(
            target.stack(),
            vec!["T-OPP".to_string()],
            "the Egg under-card was trashed"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
    }

    // §4-7-9: a face-down digivolution card cannot become the new top, so a Digimon whose only
    // digivolution card is face-down is not offered — otherwise the player picks it and nothing
    // happens.
    // A face-down digivolution card is reached by an unconditional "trash the top digivolution
    // card" like any other (§4-3-2), so the Digimon holding only one is a target and loses it.
    #[test]
    fn a_digimon_holding_only_a_face_down_card_is_offered_and_loses_it() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-025", "T-TOP"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP"]).with_facedown_digivolution(vec!["T-EGG".into()]));
        g.players[1].security = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut offered = false;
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
                        options.contains(&10),
                        "the holder of a face-down card is offered"
                    );
                    offered = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(offered);
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "the face-down card was trashed, face up: {:?}",
            c.players[1].trash
        );
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target survives");
        assert_eq!(target.stack(), vec!["T-OPP".to_string()]);
    }

    // With no opponent Digimon holding a digivolution card, the attack proceeds with no prompt.
    #[test]
    fn a_bare_opponent_is_offered_and_nothing_is_trashed() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-025", "T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // no digivolution card
        g.players[1].security = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "a bare Digimon is still offered (Q2007)");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("untouched");
        assert_eq!(host.stack(), vec!["T-OPP".to_string()], "nothing to trash");
    }
}
