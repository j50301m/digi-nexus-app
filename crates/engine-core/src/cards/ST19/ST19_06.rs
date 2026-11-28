//! ST19-06 Doggymon（ドッグモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Puppet], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] [On Deletion] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end
//!         of their turn. (This Digimon checks 1 fewer security card.)
//!
//! - effect[0]/[1] `[On Play]` + `[On Deletion]`: identical body — grant ＜Security A. -1＞ (§16-4)
//!   to 1 opponent Digimon until the end of the opponent's turn (`until_their_turn_end`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_06::TARGET;

fn grant_sec_minus_one(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST19-06",
    name: "ドッグモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Play] [On Deletion] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn. (This Digimon checks 1 fewer security card.)",
            "【登場時】【消滅時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
            "【登場時】【消滅時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》（此數碼寶貝進行確認的張數-1）。",
            "【登场时】【消灭时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定的张数-1）效果。",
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
                run: |ctx| grant_sec_minus_one(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_sec_minus_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] grants ＜Security A. -1＞ to a chosen opponent Digimon (so it checks 1 fewer card).
    #[test]
    fn on_play_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST19-06".into()];
        g.players[1].battle = vec![inst(2, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            has_keyword(e.committed(), &reg, 2, Property::SecurityAttack(-1)),
            "the opponent Digimon was granted ＜Security A. -1＞"
        );
    }

    // box #1 [On Deletion] (real drive): Doggymon is deleted by an effect and the same body grants
    // ＜Security A. -1＞ to one of the opponent's Digimon.
    #[test]
    fn on_deletion_grants_security_attack_minus_one() {
        // A p0 Digimon whose [Main] deletes iid 1 — the deletion source.
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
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
        let reg = Registry::new(vec![&CARD, &FOE, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["ST19-06"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[1].battle = vec![inst(3, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![3])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Doggymon was deleted"
        );
        assert!(
            has_keyword(c, &reg, 3, Property::SecurityAttack(-1)),
            "[On Deletion] granted ＜Security A. -1＞"
        );
    }
}
