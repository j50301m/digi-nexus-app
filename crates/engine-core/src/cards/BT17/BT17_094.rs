//! BT17-094 Ancient Guardian Deity（古の守護神） — Option / Red·Blue / play 2 / [Ten Warriors].
//! [Effect] While you have a Tamer or a Digimon with the [Hybrid] trait, you may ignore this card's
//!   color requirements.
//!   [Main] You may return 1 Digimon card with the [Hybrid] or [Ten Warriors] trait from your trash
//!     to the hand. Then, you may play 1 Digimon card with the [Ten Warriors] trait or 1 Tamer card
//!     with inherited effects from your hand with the play cost reduced by 4.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 Tamer card with inherited effects from your hand or trash
//!   without paying the cost. Then, add this card to the hand.
//! Q&A:
//!   Q2879 — the `[Main]` play step can be used WITHOUT returning a card from the trash first
//!     (each "you may" is independent).
//!   Q2880 — "a Tamer card with inherited effects" = a Tamer card with an "Inherited Effect" box in
//!     its lower text; a Tamer with only a `[Security]` box does NOT qualify.
//!
//! - colour waiver (`color_waiver`): while the controller has a Tamer OR a [Hybrid]-trait Digimon on
//!   the field (`controls_field_card`).
//! - `[Main]` (`ActiveAt::Hand`, a normal Option use — §9-1-5 trashes it after): step 1 = "you may
//!   return 1 [Hybrid]/[Ten Warriors] Digimon from trash to hand" (labeled gate then pick, Q2879
//!   independent); step 2 = "you may play 1 [Ten Warriors] Digimon OR 1 Tamer-with-inherited from
//!   hand with cost −4" (`common::play_or_use_discounted_step`, §7-1-3 cost reduced by 4).
//! - `[Security]`: "you may play 1 Tamer-with-inherited from hand or trash for free"
//!   (`common::pick_free_play_from_zones_step`), then "add this card to the hand"
//!   (`Op::ReturnThisSecurityCard`, unconditional).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_094::PLAY_GATE;
use crate::decision::prompt::catalog::bt17_094::RETURN_PICK;

/// "[Hybrid] or [Ten Warriors] trait" — any of the two traits.
fn hybrid_or_ten_warriors_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt17_094::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt17_094::TRAIT_EXACT_2.matches(&d))
}

/// "a Digimon card with the [Ten Warriors] trait" — the step-2 Digimon target.
fn ten_warriors_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt17_094::TRAIT_EXACT_2.matches(&d)
}

/// Q2880: "a Tamer card with inherited effects" = a Tamer carrying at least one INHERITED-scoped box
/// (printed `[Inherited]` effect / inherited persistent / security-debuff / digivolve-cost grant). A
/// Tamer with ONLY a `[Security]` box is excluded (the `ActiveAt::Inherited`-only test gives that).
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// The step-2 OR-predicate: a [Ten Warriors] Digimon OR a Tamer-with-inherited.
fn play_target(d: LiveCard<'_>) -> bool {
    ten_warriors_digimon(d) || tamer_with_inherited(d)
}

/// "a Tamer or a Digimon with the [Hybrid] trait on the field" — the colour waiver source.
fn tamer_or_hybrid_digimon(d: &FieldCard<'_>) -> bool {
    d.is_tamer()
        || (d.is_digimon() && crate::card_query::catalog::bt17_094::TRAIT_EXACT_1.matches(&d))
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        tamer_or_hybrid_digimon(d)
    })
}

fn main_use(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // Step 1 (Q2879 independent): "you may return 1 [Hybrid]/[Ten Warriors] Digimon from trash to hand."
    let trash_cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(hybrid_or_ten_warriors_digimon)
        })
        .map(|(i, _)| i)
        .collect();
    if !trash_cands.is_empty() {
        let opts: Vec<CardId> = trash_cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            && let Some(&index) = trash_cands.get(pos)
        {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![index],
            });
        }
    }
    if ops.is_empty() {
        return play_after_return(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| play_after_return(ctx)))
}

fn play_after_return(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    play_or_use_discounted_step(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOnly,
        play_target,
        4,
        &PLAY_GATE,
    )?;
    Ok(ops_or_nothing(ops))
}

fn security(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], tamer_with_inherited)? {
        Some(play) => Ok(Outcome::then_sequence(vec![play], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT17-094",
    name: "古の守護神",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Blue],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::TEN_WARRIORS],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card with inherited effects from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may return 1 Digimon card with the [Hybrid] or [Ten Warriors] trait from your trash to the hand. Then, you may play 1 Digimon card with the [Ten Warriors] trait or 1 Tamer card with inherited effects from your hand with the play cost reduced by 4.",
                "【メイン】自分のトラッシュから、特徴に「ハイブリッド体」/「十闘士」を持つデジモンカード1枚を手札に戻せる。その後、自分の手札から、特徴に「十闘士」を持つデジモンカード1枚か進化元効果を持つテイマーカード1枚を支払う登場コスト-4で登場できる。",
                "【主要】從我方廢卡區中，將1張擁有「混合體」/「十鬥士」特徵的數碼寶貝卡放回手牌。之後，從我方手牌中，1張擁有「十鬥士」特徵的數碼寶貝卡或1張持有進化元效果的馴獸師卡耗費登場消耗值-4即可登場。",
                "【主要】可以从我方的废弃区中，将1张拥有“混合体”/“十斗士”特征的数码宝贝卡牌放回到手牌中。此后，可以从我方的手牌中，以需支付的登场费用-4登场1张拥有“十斗士”特征的数码宝贝卡牌或1张拥有进化源效果的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ten Warriors] Digimon in hand (the step-2 play target, big cost so the −4 matters).
    static TW_DIGIMON: CardDef = CardDef {
        number: "T-TW",
        name: "Tenwarmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A Tamer WITH an inherited box (qualifies for the security / play-target predicate).
    static INH_TAMER: CardDef = CardDef {
        number: "T-INHT",
        name: "Inhtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // A Tamer with ONLY a [Security] box → NOT "with inherited effects" (Q2880).
    static SEC_ONLY_TAMER: CardDef = CardDef {
        number: "T-SECT",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn predicates() {
        assert!(tamer_with_inherited(LiveCard::loose(&INH_TAMER)));
        assert!(
            !tamer_with_inherited(LiveCard::loose(&SEC_ONLY_TAMER)),
            "Q2880: security-only Tamer excluded"
        );
        assert!(ten_warriors_digimon(LiveCard::loose(&TW_DIGIMON)));
    }

    // [Main]: return a [Ten Warriors] Digimon from trash → play a [Ten Warriors] Digimon at cost −4.
    #[test]
    fn main_returns_from_trash_then_plays_discounted() {
        for (do_return, do_play) in [(true, true), (true, false), (false, true)] {
            let reg = Registry::new(vec![&CARD, &TW_DIGIMON]);
            let mut g = game();
            // A Hybrid source waives the red/blue Option requirement.
            g.players[0].hand = vec!["BT17-094".into()];
            if !do_return {
                g.players[0].hand.push("T-TW".into());
            }
            g.players[0].trash = vec!["T-TW".into()];
            g.players[0].battle.push(inst(1, &["T-TW"])); // a [Hybrid] Digimon waiver source
            let mem_before = g.memory;
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d");
                let answer_yes = if d.prompt.label.as_ref() == Some(&RETURN_PICK) {
                    do_return
                } else {
                    do_play
                };
                let kind = d.kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if answer_yes { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            // Use costs 2; accepting the independent play costs another 7 − 4 = 3.
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-TW") && i.iid != 1),
                do_play
            );
            if do_return && !do_play {
                assert_eq!(c.players[0].hand, vec!["T-TW".to_string()]);
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                c.memory,
                mem_before - 2 - if do_play { 3 } else { 0 },
                "use 2 + optional discounted play 3"
            );
            assert!(
                c.players[0].trash.iter().any(|x| x == "BT17-094"),
                "the used Option was trashed"
            );
        }
    }

    // [Security]: play a Tamer-with-inherited from hand for free, then add this card to the hand.
    #[test]
    fn security_plays_inherited_tamer_then_returns_to_hand() {
        for do_play in [true, false] {
            let reg = Registry::new(vec![&CARD, &INH_TAMER, &TW_DIGIMON]);
            let mut g = game();
            g.players[0].battle.push(inst(1, &["T-TW"])); // attacker
            g.players[1].security = vec!["BT17-094".into()];
            g.players[1].hand = vec!["T-INHT".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if do_play { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-INHT")),
                do_play
            );
            assert_eq!(r, StepResult::Idle);
            assert!(
                c.players[1].hand.iter().any(|x| x == "BT17-094"),
                "the security card was added to the hand"
            );
            assert!(
                !c.players[1].trash.iter().any(|x| x == "BT17-094"),
                "it did not go to the trash"
            );
        }
    }
}
