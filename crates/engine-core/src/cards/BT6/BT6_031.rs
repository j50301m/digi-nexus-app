//! BT6-031 Tinkermon（ティンカーモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Fairy], Virus.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Deletion] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon
//!         checks 1 fewer security cards) until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` (`When::OnDeletion`): a mandatory labeled pick of 1 opponent Digimon, granted
//! ＜Security Attack -1＞ (`Op::GrantKeyword { Kw::SecurityAttack(-1) }`). Duration: "until the end
//! of your opponent's next turn" — on YOUR turn that survives to the opponent's upcoming turn
//! (`Duration::UntilEndOfOpponentsNextTurn`); Q1420: activated on the OPPONENT's turn it lasts until
//! the end of THAT turn (`Duration::ThisTurn`). The shared `common::until_their_turn_end` picks the
//! right duration by reading WHEN the [On Deletion] fired (an [On Deletion] can fire on either turn).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_031::SECATK_DOWN_PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECATK_DOWN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    // Q1420: fired on the opponent's turn → ThisTurn; on your turn → survives to the opponent's next.
    let duration = match until_their_turn_end(ctx) {
        Duration::ThisTurn => Duration::ThisTurn,
        _ => Duration::UntilEndOfOpponentsNextTurn,
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-031",
    name: "ティンカーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon checks 1 fewer security cards) until the end of your opponent's next turn.",
            "【消滅時】次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
            "【消滅時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
            "【消灭时】直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A simple effect that deletes 1 opponent Digimon (drives Tinkermon's [On Deletion]).
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: when Tinkermon (p1's) is deleted by p0's effect, p1 (Tinkermon's controller)
    // grants ＜Security Attack -1＞ to 1 of p0's Digimon. Net check count of a 1-base attacker → 0.
    #[test]
    fn on_deletion_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &OPP, &KILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0 deletes
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].battle.push(inst(1, &["T-OPP"])); // p0's Digimon (the SecAtk-1 recipient)
        g.players[1].battle.push(inst(10, &["BT6-031"])); // p1's Tinkermon (to be deleted)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // p0 deletes Tinkermon
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // p1 picks p0's iid 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(-1)),
            "p0's Digimon got ＜Security Attack -1＞"
        );
    }
}
