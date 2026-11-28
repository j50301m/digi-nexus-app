//! BT9-009 Guilmon (X Antibody)（ギルモンX抗体） — Red Digimon, Lv.3, DP 3000, play cost 4, Rookie,
//! [Dark Dragon]/[X Antibody], Virus.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Guilmon]
//!         [When Digivolving] Delete 1 of your opponent's Digimon with 3000 DP or less.
//! Inherited: [Your Turn] Add 1000 to the maximum DP you can choose with DP-based deletion effects.
//! Security: (none)
//! Q1799/Q1800: only written numeric DP-deletion thresholds increase, not a live-DP reference.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_009::DELETE_PICK;

fn when_digivolving_delete(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(cap),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT9-009",
    name: "ギルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ギルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【進化時】DP3000以下の相手のデジモン1体を消滅させる。",
            "【進化時】消滅對方1隻DP值3000以下的數碼寶貝。",
            "【进化时】消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_delete(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 1000,
                scope: DpDeletionCapScope::YourEffects,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DP3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DP4000: CardDef = CardDef {
        number: "T-4K",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from [Guilmon] (cost 0): the 3000 foe is in range, the 4000 is not (no cap
    // bonus since Guilmon X has no buried provider here).
    #[test]
    fn digivolves_from_guilmon_and_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &DP3000, &DP4000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].hand = vec!["BT9-009".into()];
        g.players[0].deck = vec!["T-GUIL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-4K"]));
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the 3000 foe is in range");
                    assert!(
                        !options.contains(&11),
                        "the 4000 foe is out of range (no cap bonus)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 4000 foe survives"
        );
    }

    // Inherited PROVIDER (M1): with Guilmon X buried as a digivolution card on the controller's stack
    // (a live `[Your Turn]` provider), the cap bonus is +1000 → a numeric delete card can reach 4000.
    #[test]
    fn provider_raises_cap_by_1000() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &DP4000]);
        let mut g = Game::new();
        g.turn = 0;
        // Guilmon X buried under a Guilmon top = a live inherited provider on p0's board.
        g.players[0].battle.push(inst(1, &["BT9-009", "T-GUIL"]));
        // A standalone Ctx-free check via dp_deletion_cap_bonus would need a Ctx; instead exercise it
        // through effective reads: the provider contributes Modifier::DpDeletionCapBonus { amount: 1000, scope: DpDeletionCapScope::YourEffects }.
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 1000,
                    scope: DpDeletionCapScope::YourEffects
                }
            )),
            "the buried Guilmon X grants +1000 to the DP-deletion cap on the controller's turn"
        );
        // On the opponent's turn the [Your Turn] provider is inactive.
        g.turn = 1;
        let mods_opp = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods_opp
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            "[Your Turn] provider contributes nothing on the opponent's turn"
        );
    }
    #[test]
    fn inherited_bonus_changes_which_digimon_is_deleted() {
        crate::persistent_test_support::assert_deletion_cap(&CARD, 1000);
    }
}
