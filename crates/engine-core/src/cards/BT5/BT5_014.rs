//! BT5-014 OmniShoutmon（オメガシャウトモン） — Red Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Dragonkin], Data.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: Your [Shoutmon] can digivolve into this card in your hand for a memory cost of 4, ignoring
//!         this card's digivolution requirements.
//! Inherited: [Your Turn] While this Digimon has ＜Blitz＞, it gains ＜Security Attack +1＞. (This
//!            Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! - effect (N6, `conditional_digivolve_from`): the alternate digivolve line is printed on THIS
//!   in-hand card naming the SOURCE — "your [Shoutmon] can digivolve INTO this card". This is the
//!   TARGET-side conditional line (BT2-111 Beelzemon shape), NOT O1 `digivolve_grants`. Bare
//!   "[Shoutmon]" = exact name → `from_name: Some("シャウトモン")` (alias-aware `name_is`); cost 4;
//!   `condition: |_| true` (unconditional). Scanned in `Sim::digivolve_costs` on the in-hand def;
//!   the printed Red Lv.4 cost-3 line stays available independently. Q1291 — only a BATTLE-area
//!   Shoutmon (not one in breeding) is a valid source. Q1292 — the inherited ＜Sec A.+1＞ is a
//!   static "while has Blitz" grant, not attack-gated.
//! - inherited `[Your Turn]` ＜Sec A.+1＞ while has ＜Blitz＞: a `PersistentApply::KeywordGate`
//!   (reads Blitz → grants SecurityAttack(1)); the engine reads Blitz one level down
//!   iteration (BT2-057 idiom).

use crate::cards::prelude::*;

fn always(_pctx: &PersistentCtx) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    number: "BT5-014",
    name: "オメガシャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("シャウトモン"), // bare "[Shoutmon]" — exact-name (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 4,
        condition: always,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::KeywordGate {
            reads: Property::Blitz,
            grants: &[Property::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Shoutmon] (Lv.3) — the conditional digivolve source. NOT a valid printed-line source (the
    // printed line wants Red Lv.4), so the only way it digivolves into OmniShoutmon is the N6 line.
    static SHOUTMON: CardDef = CardDef {
        number: "T-SHOUT",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-Shoutmon Lv.3 — must NOT be able to use the conditional line.
    static OTHER3: CardDef = CardDef {
        number: "T-OTH3",
        name: "Other3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ＜Blitz＞-carrying top (for the inherited gate test).
    static BLITZ_TOP: CardDef = CardDef {
        number: "T-BTOP",
        name: "BlitzTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        properties: &[Property::Blitz],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "PlainTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn shoutmon_digivolves_into_omnishoutmon_for_four() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &OTHER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-SHOUT"])); // a battle-area Shoutmon (Q1291)
        g.players[0].battle.push(inst(2, &["T-OTH3"])); // a non-Shoutmon — line unavailable
        g.players[0].hand = vec!["BT5-014".into()];
        g.players[0].deck = vec!["T-SHOUT".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "[Shoutmon] source can use the N6 cost-4 line"
        );
        assert!(!sim.can_digivolve(0, 0, 2), "a non-Shoutmon source cannot");
        // Drive the digivolve: cost 4 paid (8 → 4).
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 4, "cost-4 conditional line paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT5-014")
        );
    }

    #[test]
    fn inherited_security_attack_while_blitz() {
        let reg = Registry::new(vec![&CARD, &BLITZ_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT5-014", "T-BTOP"])); // top HAS Blitz → gains Sec A.+1
        g.players[0].battle.push(inst(2, &["BT5-014", "T-PTOP"])); // top lacks Blitz → no grant
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "Blitz ⇒ Sec A.+1"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "no Blitz ⇒ none"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited gate contributes ＜Security Attack +1＞
    /// (proven above), so the fold lands a `MOD\tBT5-014` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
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
        let reg = Registry::new(vec![&CARD, &BLITZ_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT5-014", "T-BTOP"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1))); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
