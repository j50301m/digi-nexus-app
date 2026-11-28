//! ST18-06 Kiwimon（キウイモン） — Green Digimon, Lv.4, DP 3000, play cost 3, Champion, [Ancient Bird], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [On Play] [On Deletion] Suspend 1 of your opponent's Digimon.
//!         (Rule) Trait: Has [Vegetation] Type.
//! Inherited: (none)
//! Security: (none)
//!
//! - effects[0]/[1]: the shared "suspend 1 of your opponent's Digimon" body registered on BOTH
//!   `When::OnPlay` and `When::OnDeletion` (§15-8-3-5 self-trigger on the deleted card). On deletion the
//!   instance is gone (`self_iid == None`), but the suspend reads `opponent_digimon()` from the
//!   owner's `controller`, so it still works.
//! - `rule_traits` adds [Vegetation] (the (Rule) Trait) on top of [Ancient Bird].

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_06::SUSPEND_PROMPT;

fn suspend_opponent(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?;
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST18-06",
    name: "キウイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::ANCIENT_BIRD],
    rule_traits: &["植物型"],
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
            "[On Play] [On Deletion] Suspend 1 of your opponent's Digimon.",
            "【登場時】【消滅時】相手のデジモン1体をレストさせる。",
            "【登場時】【消滅時】使對方1隻數碼寶貝休息。",
            "【登场时】【消灭时】将对方的1只数码宝贝转换为休息状态。",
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
                run: |ctx| suspend_opponent(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_opponent(ctx),
            },
        ),
    ],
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-06".into()];
        g.players[1].battle = vec![inst(2, &["T-OPP"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
    }

    // Box coverage: effect[1] `[On Deletion]` — Kiwimon (3000) loses the battle it
    // declared against a 5000 defender, and its deletion suspends the OTHER opponent Digimon.
    #[test]
    fn on_deletion_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["ST18-06"], false)); // 3000 — loses the battle
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // 5000, suspended (§11-2-6 target)
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // the suspend target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Kiwimon lost the battle and was deleted"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "[On Deletion] suspended the chosen opponent Digimon"
        );
    }

    #[test]
    fn has_vegetation_rule_trait() {
        assert!(test_base_traits(&CARD).any(|t| t == "植物型"));
        assert!(test_base_traits(&CARD).any(|t| t == "古代鳥型"));
    }
}
