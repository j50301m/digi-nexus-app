//! EX3-061 Dinobeemon（ディノビーモン） — Purple/Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Mutant], Free,
//! rarity U.
//! Digivolve: Purple/Red Lv.4, cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: [Special Digivolution Condition] [DNA Digivolve]0 from purple Lv.4 + red Lv.4
//!         [When Digivolving] When DNA digivolving, you may play 1 [Paildramon] from your trash
//!         without paying the cost.
//!         [On Deletion] You may play 1 [Wormmon] from your trash without paying the cost.
//! Inherited: [Your Turn] While this Digimon has [Imperialdramon] in its name, it can also attack your
//!            opponent's unsuspended Digimon.
//! Security: (none)

use crate::card_query::catalog::ex3_061 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_061::PLAY_PAILDRAMON_GATE;
use crate::decision::prompt::catalog::ex3_061::PLAY_WORMMON_GATE;

fn is_paildramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_PAILDRAMON.matches(&d)
}
fn is_wormmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_WORMMON.matches(&d)
}

/// `[When Digivolving]`: only when DNA digivolving, you may play 1 [Paildramon] from your trash free.
fn when_digivolving_play_paildramon(ctx: &ActivationCtx) -> RunResult {
    let Event::Digivolved { dna, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !dna {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_paildramon, &PLAY_PAILDRAMON_GATE)
}

/// `[On Deletion]`: you may play 1 [Wormmon] from your trash free.
fn on_deletion_play_wormmon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_wormmon, &PLAY_WORMMON_GATE)
}

/// `[Your Turn]` while the HOST's active top name contains "Imperialdramon" → may also attack the
/// opponent's UNSUSPENDED Digimon.
fn attack_unsuspended_while_imperialdramon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-061",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Wormmon] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「ワームモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「蟲蟲獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“虫虫兽”。",
            ),
        },
        EffectText {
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
                "[When Digivolving] When DNA digivolving, you may play 1 [Paildramon] from your trash without paying the cost.",
                "【進化時】ジョグレス進化していたとき、自分のトラッシュから、「パイルドラモン」1枚をコストを支払わずに登場できる。",
                "【進化時】合體進化時，從我方廢卡區中，1張「機甲龍獸」不需耗費消耗值即可登場。",
                "【进化时】当进行了合步进化时，可以从我方的废弃区中，不支付费用登场1张“机甲龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play_paildramon(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_wormmon(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: attack_unsuspended_while_imperialdramon_condition,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PAILDRAMON: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An Imperialdramon-named host so the inherited AttackUnsuspended persistent keys on it.
    static IMP_HOST: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    static WORMMON: CardDef = CardDef {
        number: "T-WORM",
        name: "ワームモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A defender big enough to delete Dinobeemon (8000) in battle.
    static BIG_FOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DNA digivolve (purple Lv.4 + red Lv.4) → [When Digivolving] (DNA) plays 1 [Paildramon] from trash.
    #[test]
    fn dna_digivolve_plays_paildramon_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE4, &RED4, &PAILDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P4"])); // purple Lv.4 source
        g.players[0].battle.push(inst(2, &["T-R4"])); // red Lv.4 source
        g.players[0].hand = vec!["EX3-061".into()];
        g.players[0].deck = vec!["T-P4".into(); 2];
        g.players[0].trash = vec!["T-PAIL".into()]; // a [Paildramon] to recur
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in to play Paildramon
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PAIL")),
            "a [Paildramon] was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PAIL"),
            "the trash copy was consumed"
        );
    }

    // Box coverage: effect[1] `[On Deletion]` — Dinobeemon loses the battle it declared
    // against a 12000 defender, and its deletion recurs a [Wormmon] from the trash for free.
    #[test]
    fn on_deletion_plays_wormmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &WORMMON, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX3-061"]));
        let mut foe = inst(10, &["T-BIG"]);
        foe.suspended = true; // §11-2-6: only a suspended Digimon may be attacked
        g.players[1].battle.push(foe);
        g.players[0].trash = vec!["T-WORM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dinobeemon lost the battle and was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WORM")),
            "[On Deletion] played the [Wormmon] from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-WORM"),
            "the trash copy was consumed"
        );
    }

    // Inherited [Your Turn]: with Dinobeemon under an Imperialdramon-named host, the host may attack
    // unsuspended Digimon (Modifier::AttackUnsuspended) on the controller's own turn.
    #[test]
    fn inherited_attack_unsuspended_while_imperialdramon() {
        let reg = Registry::new(vec![&CARD, &IMP_HOST]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-061", "T-IMP"])); // Imperialdramon over Dinobeemon
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "Imperialdramon host may attack unsuspended (inherited [Your Turn])"
        );
        // Opponent's turn → the [Your Turn] persistent is off.
        let mut g2 = g.clone();
        g2.turn = 1;
        assert!(
            !crate::collect_modifiers(&g2, &reg, 1)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "[Your Turn] gate: off on the opponent's turn"
        );
    }

    // Inherited negative: a non-Imperialdramon top does NOT get the permission.
    #[test]
    fn inherited_no_permission_without_imperialdramon_name() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-061"])); // Dinobeemon as the active top (own name)
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "no [Imperialdramon] in the host name ⇒ no permission"
        );
    }
    #[test]
    fn inherited_permission_allows_attacking_ready_digimon() {
        let reg = Registry::new(vec![&CARD, &IMP_HOST, &WORMMON]);
        for source in [true, false] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            let stack = if source {
                vec![CARD.number.into(), IMP_HOST.number.into()]
            } else {
                vec![IMP_HOST.number.into()]
            };
            g.players[0].battle.push(Instance::new(1, stack));
            g.players[1]
                .battle
                .push(Instance::new(2, vec![WORMMON.number.into()]));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2)
                }),
                StepResult::Idle
            );
            assert_eq!(e.refusals().is_empty(), source);
            assert_eq!(e.committed().players[1].battle.is_empty(), source);
        }
    }
}
