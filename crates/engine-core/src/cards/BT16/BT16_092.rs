//! BT16-092 Invincible Dragon-Insect Fusion（無敵の竜昆合体） — Option / Blue/Green / play cost 3
//! [Effect]
//!   [Main] You may play 1 [ExVeemon] or [Stingmon] from your hand without paying the cost. Then, 2 of
//!     your Digimon may DNA digivolve into a Digimon card in your hand. Until the end of your
//!     opponent's turn, the Digimon this effect DNA digivolved can't be deleted in battle and gains
//!     ＜Blocker＞.
//! [Inherited] (none)
//! [Security] You may play 1 [Veemon] or [Wormmon] from your hand or trash without paying the cost.
//!   Then, add this card to the hand.
//! Q&A: Q2692 — you CAN play a Digimon WITHOUT DNA digivolving. Q2693 — you may skip the play and DNA
//!   digivolve using 2 Digimon ALREADY in the battle area.
//!
//! The Adventure-02 DNA-fusion option keeps its printed sequence and actual fusion receipt:
//!
//! - `[Security]`: optional free play of 1 [Veemon]/[Wormmon] from hand/trash, then add this card to
//!   hand.
//!
//! References: §15-8-3-7.

use crate::card_query::catalog::bt16_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_092::SEC_PLAY_GATE;

use crate::decision::prompt::catalog::bt16_092::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt16_092::PLAY_PICK;
/// A Digimon named [ExVeemon] or [Stingmon] (the [Main] hand free-play candidate).
fn exveemon_or_stingmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d))
}
/// A Digimon named [Veemon] or [Wormmon] (the security free-play candidate).
fn veemon_or_wormmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_1.matches(&d) || query::NAME_EXACT_WORMMON.matches(&d))
}

fn main_invincible_fusion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (1) "You may play 1 [ExVeemon]/[Stingmon] free." (labeled gate → pick)
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(exveemon_or_stingmon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !play_cands.is_empty() {
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&sel) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some(&(hand_idx, _)) = play_cands.get(sel)
        {
            // The DNA half runs in the continuation, on the board and hand as they stand after
            // the play (§15-8-3-7): the played Digimon is an ordinary source, its card is out
            // of the hand, and every other hand index is the real one.
            return Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_idx,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                |ctx, _applied| then_dna_and_protect(ctx),
            ));
        }
    }
    // Nothing played (declined, or no candidate): the DNA half is the whole effect.
    then_dna_and_protect(ctx)
}

/// "Then, 2 of your Digimon may DNA digivolve into a Digimon card in your hand. That Digimon can't
/// be deleted in battle and gains ＜Blocker＞ until the end of your opponent's turn." — the sources
/// and the hand are read on the current board; the DNA result is the instance the fusion reported
/// (a DNA the executor rejected reports none ⇒ nothing is granted).
fn then_dna_and_protect(ctx: &Ctx) -> RunResult {
    let dna_hand: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && !d.dna().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let source_pool: Vec<DnaSourceCand> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .map(DnaSourceCand::Field)
        .collect();
    if dna_hand.is_empty() || source_pool.len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: dna_hand,
        },
        DnaSourceSlots::PoolMin0(source_pool),
        None,
        &DNA_SET_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }],
        |ctx, applied| {
            // The fusion result is the instance the DNA digivolution reported.
            let Some(result) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing);
            };
            let dur = until_their_turn_end(ctx);
            Ok(Outcome::Sequence(vec![
                Op::GrantImmunity {
                    targets: vec![result.clone()],
                    immunity: Immunity::DeletionInBattle,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![result],
                    keyword: Kw::Blocker,
                    duration: dur,
                },
            ]))
        },
    ))
}

fn security_play_add_self(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        veemon_or_wormmon,
        &SEC_PLAY_GATE,
    )?;
    Ok(match play {
        Some(op) => Outcome::then_sequence(vec![op], |_ctx, _applied| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        }),
        None => Outcome::Sequence(vec![Op::ReturnThisSecurityCard]),
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT16-092",
    name: "無敵の竜昆合体",
    card_type: CardType::Option,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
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
                "[Main] You may play 1 [ExVeemon] or [Stingmon] from your hand without paying the cost. Then, 2 of your Digimon may DNA digivolve into a Digimon card in your hand. Until the end of your opponent's turn, the Digimon this effect DNA digivolved can't be deleted in battle and gains ＜Blocker＞.",
                "【メイン】自分の手札から、「エクスブイモン」/「スティングモン」1枚をコストを支払わずに登場できる。その後、自分のデジモン2体で手札のデジモンカードにジョグレス進化できる。相手のターン終了まで、この効果でジョグレス進化したデジモンはバトルでは消滅せず、≪ブロッカー≫を得る。",
                "【主要】從我方手牌中，1張「V仔獸EX」/「飛蟲獸」不需耗費消耗值即可登場。之後，可以將我方2隻數碼寶貝合體進化成手牌中的數碼寶貝卡。在對方回合結束前，以此效果合體進化的數碼寶貝在對戰中不會消滅，並獲得《格擋》。",
                "【主要】可以从我方的手牌中，不支付费用登场1张“XV兽”/“飞虫兽”。此后，可以将我方2只数码宝贝合步进化成手牌中的数码宝贝卡牌。直到对方的回合结束为止，通过此效果合步进化成的数码宝贝在战斗中不会被消灭，获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Veemon] or [Wormmon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「ブイモン」/「ワームモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「V仔獸」/「蟲蟲獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“V仔兽”/“虫虫兽”。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_invincible_fusion(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EXVEEMON: CardDef = CardDef {
        number: "T-EXVE",
        name: "エクスブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static STINGMON: CardDef = CardDef {
        number: "T-STIN",
        name: "スティングモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DNA-capable Lv.5 hand card (blue Lv.4 + green Lv.4) — Paildramon-shaped.
    static PAILDRAMON: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &EXVEEMON,
            &STINGMON,
            &PAILDRAMON,
            &VEEMON,
            &BLUE4,
            &GREEN4,
        ])
    }

    // §B-3b: the DNA half runs on the board AFTER the play — the just-played [ExVeemon] is
    // an ORDINARY field source (no predicted iid) and the Paildramon is taken from its real
    // post-play hand index, so it ends up as a digivolution card of the fusion result.
    #[test]
    fn the_just_played_digimon_is_a_real_dna_source() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-VEE")); // §4-22 blue presence; Lv.3, not a DNA source
        g.players[0].battle.push(inst(2, "T-G4")); // the green Lv.4 partner
        g.players[0].hand = vec!["BT16-092".into(), "T-EXVE".into(), "T-PAIL".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-PAIL",
                    &["T-EXVE", "T-G4"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-PAIL"))
            .expect("the DNA digivolved Paildramon");
        assert!(
            dna.stack().iter().any(|x| x == "T-EXVE"),
            "the just-played [ExVeemon] was one of the fusion sources, got {:?}",
            dna.stack()
        );
        assert!(
            crate::has_keyword(c, &reg, dna.iid, Property::Blocker),
            "the result — identified after the fusion — gained ＜Blocker＞"
        );
    }

    // [Main] Q2693: DNA digivolve 2 in-play Digimon into Paildramon → it can't be deleted in battle +
    // gains ＜Blocker＞.
    #[test]
    fn main_dna_grants_immunity_and_blocker() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B4")); // blue Lv.4 source
        g.players[0].battle.push(inst(2, "T-G4")); // green Lv.4 source
        g.players[0].hand = vec!["BT16-092".into(), "T-PAIL".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Q2693: no [ExVeemon]/[Stingmon] in hand → the play gate is skipped, so the only
                // YesNo gate is the DNA gate (the immunity/＜Blocker＞ grant is automatic) — accept it.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the hand Paildramon target + the two field sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-PAIL",
                    &["T-B4", "T-G4"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-PAIL"))
            .expect("DNA digivolved Paildramon on the field");
        assert!(
            crate::has_keyword(c, &reg, dna.iid, Property::Blocker),
            "the DNA result gained ＜Blocker＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, dna.iid)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the DNA result can't be deleted in battle"
        );
    }

    // Q2692: play a Digimon WITHOUT DNA digivolving → no grant (it needs a DNA result).
    #[test]
    fn main_play_without_dna() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        // §4-22: the Blue/Green Option needs a blue AND a green field card to be USABLE.
        g.players[0].battle.push(inst(1, "T-B4")); // blue field card (colour requirement)
        g.players[0].battle.push(inst(2, "T-G4")); // green field card (colour requirement)
        g.players[0].hand = vec!["BT16-092".into(), "T-STIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Accept the play gate; with no DNA-capable hand card (only Stingmon) no DNA gate appears.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-STIN"))
            .expect("Stingmon played");
        assert!(
            !crate::has_keyword(c, &reg, played.iid, Property::Blocker),
            "no grant without DNA"
        );
    }

    // [Security]: play a [Veemon]/[Wormmon] for free, then add this card to hand.
    #[test]
    fn security_plays_and_adds_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-EXVE")); // p1 attacker
        g.players[0].hand = vec!["T-VEE".into()];
        g.players[0].security = vec!["BT16-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEE")),
            "a [Veemon] played for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT16-092".to_string()),
            "the Option added to hand"
        );
    }

    // A DNA the breeding lock (BT13-007) refuses reports no instance: nothing on the board gains
    // ＜Blocker＞ or the in-battle deletion immunity.
    #[test]
    fn a_dna_that_did_not_happen_grants_nobody() {
        let reg = Registry::new(vec![
            &CARD,
            &EXVEEMON,
            &STINGMON,
            &PAILDRAMON,
            &VEEMON,
            &BLUE4,
            &GREEN4,
            &crate::cards::card_bt13_007::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B4"));
        g.players[0].battle.push(inst(2, "T-G4"));
        g.players[0].breeding.push(inst(20, "BT13-007")); // "[Your Turn] All of your Digimon can't digivolve."
        g.players[0].hand = vec!["BT16-092".into(), "T-PAIL".into()];
        g.players[0].deck = vec!["T-B4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-PAIL",
                    &["T-B4", "T-G4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PAIL")),
            "the lock refused the DNA digivolution"
        );
        for iid in [1, 2] {
            assert!(
                !crate::has_keyword(c, &reg, iid, Property::Blocker),
                "the would-be source {iid} gained nothing"
            );
            assert!(
                !crate::collect_modifiers(c, &reg, iid)
                    .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
                "the would-be source {iid} gained no immunity"
            );
        }
    }
    #[test]
    fn security_declined_play_still_returns_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[1].battle.push(inst(1, "T-EXVE"));
        g.players[0].hand = vec!["T-VEE".into()];
        g.players[0].security = vec!["BT16-092".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("may play").kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.is_empty());
        assert_eq!(
            c.players[0].hand,
            vec!["T-VEE".to_string(), "BT16-092".to_string()]
        );
        assert!(c.players[0].security.is_empty());
        assert!(c.players[0].trash.is_empty());
    }
    #[test]
    fn security_blocked_play_keeps_hand_card_and_returns_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        // Synthetic public play prohibition; the Security return is independent of success.
        g.cant_play_digimon_by_effect = Some(0);
        g.players[1].battle.push(inst(1, "T-EXVE"));
        g.players[0].hand = vec!["T-VEE".into()];
        g.players[0].security = vec!["BT16-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..6 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let answer = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                kind => panic!("unexpected decision: {kind:?}"),
            };
            r = e.answer_choice(answer);
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.is_empty());
        assert_eq!(
            c.players[0].hand,
            vec!["T-VEE".to_string(), "BT16-092".to_string()]
        );
        assert!(c.players[0].security.is_empty());
        assert!(c.players[0].trash.is_empty());
    }
}
