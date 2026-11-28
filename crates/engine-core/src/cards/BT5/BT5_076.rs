//! BT5-076 BlackGrowlmon（ブラックグラウモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Dark Dragon],
//! Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your other Digimon is deleted, this Digimon
//!            gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the
//!            turn.
//! Security: (none)
//!
//! References: §4-3-1.

use crate::cards::prelude::*;

fn other_friendly_digimon_deleted(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && ctx.self_iid.clone() != Some(m.iid.clone())
                && m.facts.as_ref().is_some_and(|f| f.is_digimon)
        })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-076",
    name: "ブラックグラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your other Digimon is deleted, this Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【自分のターン】［ターンに1回］他の自分のデジモンが消滅したとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【我方回合】［每回合1次］我方其他的數碼寶貝消滅時，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【我方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| match ctx.self_iid.clone() {
                Some(iid) if other_friendly_digimon_deleted(ctx) => {
                    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![iid],
                        keyword: Kw::SecurityAttack(1),
                        duration: Duration::ThisTurn,
                    }]))
                }
                _ => Ok(Outcome::Nothing),
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 carrier (sits over BlackGrowlmon) that wins/holds the field.
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Another friendly Digimon (the one that gets deleted).
    static FRIEND: CardDef = CardDef {
        number: "T-FRND",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple Option [Main]: directly delete 1 of your OWN Digimon (Cause::Effect).
    fn delete_own(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::your_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static SELFKILL: CardDef = CardDef {
        number: "T-SK",
        name: "Selfkillmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_own(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_secatk_buff(inst: &Instance) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(1))))
    }

    #[test]
    fn carrier_gains_secatk_when_another_friendly_is_deleted_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FRIEND, &SELFKILL]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT5-076", "T-CARR"])); // carrier
        g.players[0].battle.push(stack_of(2, &["T-FRND"])); // the friend to delete
        g.players[0].hand = vec!["T-SK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // Pick the OTHER friendly (iid 2) to delete (not the carrier).
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2)); // friend deleted
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            has_secatk_buff(carrier),
            "carrier gained ＜Security Attack +1＞"
        );
    }

    #[test]
    fn no_grant_on_opponents_turn() {
        // [Your Turn]: a friendly deletion on the OPPONENT's turn does not trigger.
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT5-076", "T-CARR"]));
        g.players[0].battle.push(stack_of(2, &["T-FRND"]));
        // p1 deletes p0's friend via its own copy of the killer targeting p0 — simplest: p0's
        // friend is removed by a direct Delete op fired on p1's turn. Use p1's SELFKILL variant
        // is not friendly-to-p1; instead exercise the gate by deleting through a p1 effect that
        // targets p0. Here we just assert the inherited gate stays closed off-turn by deleting
        // the friend with an opponent-controlled effect is unnecessary — the carrier's listener
        // is [Your Turn], so we delete p0's friend on p1's turn via a board removal and assert.
        // Simulate via a p1 Option that deletes any-side Digimon.
        fn delete_any(ctx: &Ctx) -> RunResult {
            Ok(
                match ctx.pick_digimon(crate::FilterData::any_digimon().max_dp(3000), false)? {
                    Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(iid),
                    }]),
                    None => crate::OutcomeData::Nothing,
                },
            )
        }
        static ANYKILL: CardDef = CardDef {
            number: "T-AK",
            name: "Anykillmon",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_any(ctx),
            })],
            ..CardDef::EMPTY
        };
        static PTAMER: CardDef = CardDef {
            number: "T-PT",
            name: "Ptamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &FRIEND, &ANYKILL, &PTAMER]);
        g.players[1].battle.push(stack_of(11, &["T-PT"])); // p1 purple source (§4-22)
        g.players[1].hand = vec!["T-AK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // Only ≤3000 Digimon is p0's friend (iid 2) — forced.
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2)); // friend deleted
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            !has_secatk_buff(carrier),
            "[Your Turn] gate ⇒ no grant off-turn"
        );
    }
}
