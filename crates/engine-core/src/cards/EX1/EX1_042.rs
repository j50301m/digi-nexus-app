//! EX1-042 Rosemon（ロゼモン） — Digimon / Green / Lv.6 / DP 11000 / play 11 / Mega / Data / [Fairy].
//!   Digivolve: Green Lv.5: Cost 3.
//! Effect: [Your Turn] This Digimon gets +1000 DP for each of your opponent's suspended Digimon.
//!         [When Attacking] Suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_042::SUSPEND_PICK;
fn when_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX1-042",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Suspend 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体をレストさせる。",
            "【攻擊時】使對方1隻數碼寶貝休息。",
            "【攻击时】将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(InstanceFilter::opponent_digimon().suspended(true))
                    .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn]: +1000 per opponent suspended Digimon (recomputed on read); inactive on the
    // opponent's turn.
    #[test]
    fn dp_scales_with_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["EX1-042"], false));
        // No suspended opponents → base DP.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // suspended
        g.players[1].battle.push(inst(12, &["T-OPP"], false)); // active → not counted
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 2000);
        // [Your Turn] only.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
    }

    // [When Attacking]: suspend 1 opponent Digimon.
    #[test]
    fn when_attacking_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-B5", "EX1-042"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // active target
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert!(opp.suspended, "[When Attacking] suspended the opponent");
    }
}
