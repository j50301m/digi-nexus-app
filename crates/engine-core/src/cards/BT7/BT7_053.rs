//! BT7-053 Dinorexmon（ディノレクスモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, [Dinosaur]/[X-Antibody],
//! Data.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [When Digivolving] Suspend 1 of your opponent's Digimon. That Digimon doesn't unsuspend
//!         during their next unsuspend phase.
//!         [Your Turn] This Digimon gets +1000 DP for each of your opponent's suspended Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_053::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon → whole effect does nothing
    };
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::SkipNextUnsuspend { iid: target },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-053",
    name: "ディノレクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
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
            "[When Digivolving] Suspend 1 of your opponent's Digimon. That Digimon doesn't unsuspend during their next unsuspend phase.",
            "【進化時】相手のデジモン1体をレストさせる。そのデジモンは次の相手のアクティブフェイズではアクティブにならない。",
            "【進化時】使對方1隻數碼寶貝休息。該數碼寶貝在對方下一個活動階段無法為活動狀態。",
            "【进化时】将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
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
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn has_skip(inst: &Instance) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
    }

    // [When Digivolving]: suspend 1 opponent Digimon AND mark it SkipNextUnsuspend (unconditionally).
    #[test]
    fn when_digivolving_suspends_and_marks_skip() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"], false)); // green Lv.5 source
        g.players[0].hand = vec!["BT7-053".into()];
        g.players[0].deck = vec!["T-BASE5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // to suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let foe = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert!(foe.suspended, "the opponent Digimon was suspended");
        assert!(has_skip(foe), "and marked to skip its next unsuspend");
    }

    // [Your Turn] persistent: +1000 DP per opponent suspended Digimon (here 2 suspended → +2000).
    #[test]
    fn your_turn_plus_1000_per_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn] — Dinorexmon's controller's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["BT7-053"], false)); // 12000 base
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended
        g.players[1].battle.push(inst(12, &["T-FOE"], false)); // NOT suspended (excluded)
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000 + 2000,
            "+1000 × 2 suspended foes"
        );
        // On the OPPONENT's turn the [Your Turn] buff is inactive.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "no buff on the opponent's turn"
        );
    }
}
