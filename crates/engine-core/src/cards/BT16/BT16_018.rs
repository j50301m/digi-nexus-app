//! BT16-018 ExVeemon（エクスブイモン） — Digimon / Blue,Red / Lv.4 / DP 4000 / play 4 /
//!   digivolve Green,Purple 3 from Lv.3 (cost 3) / Champion / Free / [Mythical Dragon].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2
//!   ＜Raid＞
//!   [On Play] [When Digivolving] 1 of your Digimon can't be deleted in battle until the end of your
//!     opponent's turn.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q2617 — this [On Play]/[When Digivolving] effect ALSO prevents deletion in battles against
//!   Security Digimon (a §13-1-8-3 Security-Digimon battle is still a battle).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_018::IMMUNE_PICK;

fn grant_battle_immunity(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNE_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::GrantImmunity {
            targets: vec![target],
            immunity: Immunity::DeletionInBattle,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}
pub static CARD: CardDef = CardDef {
    number: "BT16-018",
    name: "エクスブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ブイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 of your Digimon can't be deleted in battle until the end of your opponent's turn.",
            "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体はバトルでは消滅しない。",
            "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝在對戰中不會消滅。",
            "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝在战斗中不会被消灭。",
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
                run: |ctx| grant_battle_immunity(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_battle_immunity(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MYMON: CardDef = CardDef {
        number: "T-MY",
        name: "Mymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: 1 of your Digimon gains battle-deletion immunity until end of opp turn (Q2617).
    #[test]
    fn on_play_grants_battle_immunity() {
        let reg = Registry::new(vec![&CARD, &MYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-018".into()];
        g.players[0].battle.push(inst(2, &["T-MY"])); // a friendly Digimon to protect
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the chosen Digimon gained battle-deletion immunity"
        );
    }

    // inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_plus_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-018", "T-CAR"])); // ExVeemon buried
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000 + 2000,
            "+2000 on your turn"
        );
        g.turn = 1; // opponent's turn → [Your Turn] inactive
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "no +2000 off your turn"
        );
    }

    // box1 [When Digivolving]: digivolving into ExVeemon also grants battle-deletion immunity.
    #[test]
    fn when_digivolving_grants_battle_immunity() {
        static GREEN3: CardDef = CardDef {
            number: "T-G3",
            name: "Green3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MYMON, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3; // digivolve cost 3
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"])); // digivolve target
        g.players[0].battle.push(inst(2, &["T-MY"])); // a friendly Digimon to protect
        g.players[0].hand = vec!["BT16-018".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the chosen Digimon gained battle-deletion immunity"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ブイモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
