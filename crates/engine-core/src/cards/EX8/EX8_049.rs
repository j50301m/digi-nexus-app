//! EX8-049 Golemon（ゴーレモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, Virus, [Mineral].
//! Digivolve: Black Lv.3: Cost 2 (printed same-colour cost-area line).
//! [Effect]
//!   [On Play] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_049::DEDIGI_PICK;

/// `[On Play]`/`[On Deletion]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon (mandatory pick).
fn de_digivolve_opponent(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-049",
    name: "ゴーレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [On Deletion]",
            "【登場時】【消滅時】",
            "【登場時】【消滅時】",
            "【登场时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【登場時】【消滅時】相手のデジモン1体を≪退化1≫。",
            "【登場時】【消滅時】將對方1隻數碼寶貝《退化1》。",
            "【登场时】【消灭时】将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_digivolve_opponent(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_digivolve_opponent(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that deletes iid 1 (a Cause::Effect deletion → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn only_base_black_lv3_line() {
        assert_eq!(CARD.digivolve.len(), 1, "only the printed Black Lv.3 line");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 2)
        );
    }

    // [On Play]: ＜De-Digivolve 1＞ peels the top card off the chosen opponent Digimon's stack.
    #[test]
    fn on_play_de_digivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX8-049".into()];
        // Opponent Digimon: Lv.4 under, Lv.5 top → De-Digivolve 1 trashes the top, leaving the Lv.4.
        g.players[1].battle.push(inst(10, &["T-UND", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(
            target.stack(),
            vec!["T-UND".to_string()],
            "＜De-Digivolve 1＞ trashed the top card, leaving the Lv.4 under-card"
        );
    }

    // [On Deletion]: the same body fires when Golemon is deleted by an effect.
    #[test]
    fn on_deletion_de_digivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-049"])); // Golemon
        g.players[0].battle.push(inst(2, &["T-DEL"])); // deletes iid 1
        g.players[1].battle.push(inst(10, &["T-UND", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(
            target.stack(),
            vec!["T-UND".to_string()],
            "[On Deletion] ＜De-Digivolve 1＞ also peeled the top card"
        );
    }

    // Inherited ＜Blocker＞: granted to the host while Golemon is a digivolution card; NOT on its own top.
    #[test]
    fn inherited_blocker_grant() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-049"]));
        g.players[0].battle.push(inst(2, &["EX8-049", "T-HOST"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no printed Blocker on top face"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "inherited Blocker on the host"
        );
    }
}
