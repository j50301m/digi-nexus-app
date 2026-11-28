//! BT24-039 Piximon（ピッコロモン） — Digimon / Yellow / Lv.5 / DP 6000 / play 6 / Ultimate / Data /
//!   [Fairy]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   [Security] If your opponent has a level 6 or higher Digimon, play this card without battling
//!     and without paying the cost.
//!   ＜Blocker＞ ＜Barrier＞
//! [Inherited] [On Deletion] ＜Recovery +1 ≪Deck≫＞
//! [Security] (the conditional self-play above)
//! (no official Q&A)
//!
//! - `[Security]`: the condition reads the board at check time — with an opponent Lv.6+ Digimon,
//!   `Op::PlayThisSecurityCard` (§A4: plays IMMEDIATELY, skipping the §13-1-8-3 Security-Digimon
//!   battle = "without battling"); otherwise `Outcome::Nothing` → the normal Security-Digimon
//!   battle happens.
//! - ＜Blocker＞/＜Barrier＞ = printed `Property`s.
//! - inherited `[On Deletion]` ＜Recovery +1 ≪Deck≫＞ = `Op::ToSecurityFromDeck { n: 1 }` (§16-6).

use crate::cards::prelude::*;

/// `[Security]`: with an opponent Lv.6+ Digimon on the field, play this card without battling.
fn security_play_if_lv6(ctx: &Ctx) -> RunResult {
    let has_lv6 = !ctx
        .all_digimons(Filter::opponent_digimon().min_level(6))
        .is_empty();
    if has_lv6 {
        // §A4: plays immediately, skipping the Security-Digimon battle ("without battling").
        Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
    } else {
        Ok(Outcome::Nothing) // normal §13-1-8-3 Security-Digimon battle
    }
}

/// inherited `[On Deletion]`: ＜Recovery +1 ≪Deck≫＞.
fn inherited_recovery(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-039",
    name: "ピッコロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::FAIRY,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker, Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 ≪Deck≫＞",
                "【消滅時】≪リカバリー+1《デッキ》≫",
                "【消滅時】《復活+1《卡組》》",
                "【消灭时】《恢复+1〈卡组〉》",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] If your opponent has a level 6 or higher Digimon, play this card without battling and without paying the cost.＜Blocker＞ ＜Barrier＞",
                "【セキュリティ】Lv.6以上の相手のデジモンがいるなら、バトルを行わずに、このカードをコストを支払わずに登場させる。≪ブロッカー≫≪防壁≫",
                "【安全區】若場上存在對方Lv.6以上的數碼寶貝，不進行對戰，這張卡片不需耗費消耗值即可登場。",
                "【安防】若对方场上存在Lv.6或更高等级的数码宝贝，则不进行战斗，并不支付费用登场此卡牌。\n《阻挡者》《屏障》",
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
                run: |ctx| security_play_if_lv6(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATK6: CardDef = CardDef {
        number: "T-ATK6",
        name: "Attack6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ATK5: CardDef = CardDef {
        number: "T-ATK5",
        name: "Attack5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // An effect-deletion driver (an Option that deletes 1 chosen Digimon).
    fn del_any(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::any_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_any(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(4) && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Barrier));
    }

    // [Security] with an opponent Lv.6 attacker on the field: Piximon is played WITHOUT battling —
    // the DP-12000 attacker survives untouched and Piximon lands on the defender's field.
    #[test]
    fn security_plays_without_battling_vs_lv6() {
        let reg = Registry::new(vec![&CARD, &ATK6]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacks p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK6"]));
        g.players[0].security = vec!["BT24-039".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-039")),
            "Piximon played from security (opponent has a Lv.6)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "no security battle happened — the attacker was never fought"
        );
    }

    // [Security] with only a Lv.5 attacker: the condition fails → the NORMAL Security-Digimon
    // battle happens (Piximon DP 6000 deletes the DP-4000 attacker; Piximon itself is trashed
    // after the check, §13-1-8-4).
    #[test]
    fn security_battles_normally_without_lv6() {
        let reg = Registry::new(vec![&CARD, &ATK5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK5"]));
        g.players[0].security = vec!["BT24-039".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-039")),
            "no Lv.6 → not played"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the DP-4000 attacker lost the Security-Digimon battle"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "BT24-039"),
            "the checked security card is trashed after the battle (§13-1-8-4)"
        );
    }

    // Inherited [On Deletion]: the carrier's deletion recovers 1 (deck top → security top).
    #[test]
    fn inherited_on_deletion_recovers() {
        let reg = Registry::new(vec![&CARD, &TOP, &ATK6, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-039", "T-TOP"]));
        g.players[0].deck = vec!["T-TOP".into(); 2];
        g.players[0].security = vec!["T-TOP".into()];
        g.players[1].battle.push(inst(20, &["T-ATK6"])); // the deleter's blue colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "deleted");
        assert_eq!(
            c.players[0].security.len(),
            2,
            "inherited [On Deletion] ＜Recovery +1 ≪Deck≫＞ (1 → 2)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the recovery came from the deck"
        );
    }
}
