//! ST18-11 Parrotmon（パロットモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Giant Bird], Vaccine.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [On Play] Suspend 1 of your opponent's Digimon. Then, 1 of their Digimon can't unsuspend
//!         until the end of their turn.
//! Inherited: ＜Piercing＞
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_11::RESTRICT_PROMPT;
use crate::decision::prompt::catalog::st18_11::SUSPEND_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| restrict_after_suspend(ctx),
        ));
    }
    restrict_after_suspend(ctx)
}

fn restrict_after_suspend(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, 1 of their Digimon can't unsuspend until the end of their turn."
    if let Some(r) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PROMPT)? {
        ops.push(Op::Restrict {
            iid: r,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST18-11",
    name: "パロットモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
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
            "[On Play] Suspend 1 of your opponent's Digimon. Then, 1 of their Digimon can't unsuspend until the end of their turn.",
            "【登場時】相手のデジモン1体をレストさせる。その後、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
            "【登場時】使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
            "【登场时】将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn suspends_then_restricts_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-11".into()];
        g.players[1].battle = vec![inst(2, &["T-OPP"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opponent Digimon should carry the can't-unsuspend restriction"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
