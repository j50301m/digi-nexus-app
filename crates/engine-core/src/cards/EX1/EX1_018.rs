//! EX1-018 Zudomon（ズドモン） — Digimon / Blue / Lv.5 / DP 8000 / play cost 8 / Ultimate / Vaccine / [Sea Beast].
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] Trash 1 digivolution card from the bottom of 1 of your opponent's
//!         Digimon.
//!         [Your Turn] This Digimon can also attack your opponent's unsuspended Digimon with no
//!         digivolution cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_018::TRASH_BOTTOM_PROMPT;

/// The opponent's Digimon (§4-3-1: not a Tamer with cards under it). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn opponent_targets_with_digivolution(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect()
}

fn when_digivolving_trash_bottom(ctx: &Ctx) -> RunResult {
    let cands = opponent_targets_with_digivolution(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no opponent Digimon with digivolution cards
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_BOTTOM_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid,
        count: Declared::Fixed(1),
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "EX1-018",
    name: "ズドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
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
            "[When Digivolving] Trash 1 digivolution card from the bottom of 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【進化時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【进化时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_trash_bottom(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AttackUnsuspended(
                AttackUnsuspendedScope::NoDigivolutionCards,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    // [When Digivolving]: trash the bottom digivolution card of the chosen opponent Digimon.
    #[test]
    fn digivolving_trashes_opponent_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILLER, &EGG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // digivolve source (Blue Lv.4)
        g.players[0].hand = vec!["EX1-018".into()];
        g.players[0].deck = vec!["T-F".into()]; // for the §8-1-3 rule-draw
        g.players[1].battle.push(inst(10, &["T-EGG", "T-FOE"])); // has 1 digivolution card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-FOE".to_string()]),
            "the bottom digivolution card was trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "the peeled card is in the trash"
        );
    }

    // §4-3-1: a Tamer with a card under it is not "1 of your opponent's Digimon".
    #[test]
    fn a_tamer_with_a_card_under_it_is_not_a_target() {
        static TAMER: CardDef = CardDef {
            number: "T-TAM",
            name: "Tamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &FILLER, &EGG, &FOE, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX1-018".into()];
        g.players[0].deck = vec!["T-F".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // a Digimon without digivolution cards
        g.players[1].battle.push(inst(20, &["T-EGG", "T-TAM"])); // a Tamer with a card under it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "the Tamer is not a Digimon; the bare Digimon is"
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
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "the card under the Tamer stays"
        );
    }

    // [When Digivolving] with no opponent Digimon carrying digivolution cards ⇒ nothing to trash.
    #[test]
    fn digivolving_offers_a_bare_opponent_and_trashes_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILLER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX1-018".into()];
        g.players[0].deck = vec!["T-F".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // single-card stack — no digivolution cards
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "a bare Digimon is still offered (Q2007)");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-FOE".to_string()]),
            "no digivolution card to trash — the foe is untouched"
        );
    }

    // [Your Turn]: Zudomon may attack an unsuspended opponent Digimon with no digivolution cards.
    #[test]
    fn attacks_unsuspended_no_digivolution_target() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-018"])); // 8000
        g.players[1].battle.push(inst(10, &["T-FOE"])); // UNSUSPENDED 4000, no digivolution cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 foe was deleted in battle"
        );
    }
}
