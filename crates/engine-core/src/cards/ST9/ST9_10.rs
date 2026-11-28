//! ST9-10 Snimon（スナイモン） — Green Digimon, Lv.4, DP 4000, play cost 6, Champion, [Insectoid], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Green.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//!         [On Play] Suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! `[Security]` is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`): the revealed
//! Snimon fights its §13-1-8-3 security battle, then plays for free, firing `[On Play]`. `[On
//! Play]` suspends one opponent Digimon (template ST7-06 with a suspend instead of a delete).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_10::SUSPEND_OPP;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

fn on_play_suspend(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST9-10",
    name: "スナイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(6),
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
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Suspend 1 of your opponent's Digimon.",
                "【登場時】相手のデジモン1体をレストさせる。",
                "【登場時】使對方1隻數碼寶貝休息。",
                "【登场时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying its memory cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend(ctx),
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
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_from_hand_suspends_an_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.memory = 10;
        g.players[0].hand = vec!["ST9-10".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced [On Play] suspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(opp.suspended);
    }

    #[test]
    fn security_plays_after_battle_then_suspends() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-OPP"])); // attacker (5000 > 4000 Snimon)
        g.players[0].battle.push(stack_of(2, &["T-OPP"])); // the [On Play] suspend victim
        g.players[1].security = vec!["ST9-10".into()];
        let mut e = Engine::new(g, &reg);
        // Attacker (5000) beats Snimon (4000) in the security battle, but §14-2-3 Snimon isn't
        // deleted; at end of battle it plays and [On Play] suspends one of p0's Digimon.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision // [On Play] suspend: p1 picks among p0's two Digimon
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST9-10"))
        ); // played to field
        let victim = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("victim");
        assert!(victim.suspended);
    }
}
