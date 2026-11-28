//! ST7-06 GeoGreymon（ジオグレイモン） — digimon / red / Lv.4 / DP 5000 / play 6 / Champion / Vaccine / [Dinosaur].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: 【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。【登場時】DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st7_06::DELETE_4000;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

fn on_play_delete_4000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_4000,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST7-06",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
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
                "[On Play] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【登場時】DP4000以下の相手のデジモン1体を消滅させる。",
                "【登場時】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【登场时】消灭对方1只DP不高于4000的数码宝贝。",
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
                run: |ctx| on_play_delete_4000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_from_hand_deletes_4000_or_less() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST7-06".into()];
        g.players[1].battle.push(stack_of(10, &["T-SM"])); // 3000 ⇒ eligible
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Sole ≤4000 opponent (iid 10) is the forced [On Play] delete target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    /// O3 discriminator: the Security Digimon FIGHTS first (deleting the ≤5000 checker),
    /// THEN GeoGreymon is played and its [On Play] fires. With `PlayThisSecurityCard`
    /// (immediate) the checker would not have been deleted.
    #[test]
    fn security_battle_then_play_then_on_play() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-SM"])); // attacker, 3000 (≤5000)
        g.players[0].battle.push(stack_of(2, &["T-SM"])); // the [On Play] victim, 3000
        g.players[1].security = vec!["ST7-06".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // After the security battle + play, GeoGreymon's [On Play] deletes p0's only remaining
        // ≤4000 Digimon (iid 2; iid 1 lost the battle).
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        // Attacker (3000) lost the §13-1-8-3 battle to GeoGreymon (5000) — proves the battle
        // happened before the play.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        // GeoGreymon was then played to p1's field (not trashed) …
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST7-06"))
        );
        assert!(!c.players[1].trash.iter().any(|c| c == "ST7-06"));
        // … and its [On Play] deleted p0's other ≤4000 Digimon.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(c.players[1].security.len(), 0); // the one security card was consumed
    }
}
