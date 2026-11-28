//! BT16-091 Beastly Storm Dance of Affection（慈愛の獣身嵐舞） — Option / Red/Yellow / play cost 3
//! [Effect]
//!   [Main] You may play 1 [Aquilamon] or [Gatomon] from your hand without paying the cost. Then, 2 of
//!     your Digimon may DNA digivolve into a Digimon card in your hand. The Digimon this effect DNA
//!     digivolved may gain ＜Security A. +1＞ for the turn and attack a player.
//! [Inherited] (none)
//! [Security] You may play 1 [Hawkmon] or [Salamon] from your hand or trash without paying the cost.
//!   Then, add this card to the hand.
//! Q&A: Q2689 — you CAN play a Digimon WITHOUT DNA digivolving. Q2690 — you may skip the play and DNA
//!   digivolve using 2 Digimon ALREADY in the battle area. Q2691 — the "gain ＜SecA+1＞ AND attack"
//!   is ALL-OR-NOTHING: you must choose to gain AND attack, or neither.
//!
//! The Adventure-02 DNA-fusion option keeps its printed sequence and actual fusion receipt:
//!
//! - `[Security]`: optional free play of 1 [Hawkmon]/[Salamon] from hand/trash, then add this card to
//!   hand.
//!
//! References: §15-8-3-7.

use crate::card_query::catalog::bt16_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_091::SEC_PLAY_GATE;

use crate::decision::prompt::catalog::bt16_091::GAIN_ATTACK_GATE;

use crate::decision::prompt::catalog::bt16_091::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt16_091::PLAY_PICK;
/// A Digimon named [Aquilamon] or [Gatomon] (the [Main] hand free-play candidate).
fn aquilamon_or_gatomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_GATOMON.matches(&d))
}
/// A Digimon named [Hawkmon] or [Salamon] (the security free-play candidate).
fn hawkmon_or_salamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_HAWKMON.matches(&d) || query::NAME_EXACT_SALAMON.matches(&d))
}

fn main_beastly_storm(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (1) "You may play 1 [Aquilamon]/[Gatomon] free." (labeled gate → pick)
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(aquilamon_or_gatomon))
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
                |ctx, _applied| then_dna_and_attack(ctx),
            ));
        }
    }
    // Nothing played (declined, or no candidate): the DNA half is the whole effect.
    then_dna_and_attack(ctx)
}

/// "Then, 2 of your Digimon may DNA digivolve into a Digimon card in your hand. The Digimon this
/// effect DNA digivolved may gain ＜Security A. +1＞ for the turn and attack a player." — the sources
/// and the hand are read on the current board; the DNA result is the instance the fusion reported
/// (a DNA the executor rejected reports none, so the Q2691 gate is not offered).
fn then_dna_and_attack(ctx: &Ctx) -> RunResult {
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
            // Q2691 all-or-nothing: ONE gate; on yes, ＜SecA+1＞ AND a player-only attack (the
            // BT12-100 idiom).
            if !ctx.pick_yesno_prompt(&GAIN_ATTACK_GATE)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![result.clone()],
                    keyword: Kw::SecurityAttack(1),
                    duration: Duration::ThisTurn,
                },
                Op::OptionalDigimonAttack {
                    attacker: result,
                    scope: OptionalAttackScope::Player,
                    end_of_turn: false,
                },
            ]))
        },
    ))
}

fn security_play_add_self(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        hawkmon_or_salamon,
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
    number: "BT16-091",
    name: "慈愛の獣身嵐舞",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Yellow],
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
                "[Main] You may play 1 [Aquilamon] or [Gatomon] from your hand without paying the cost. Then, 2 of your Digimon may DNA digivolve into a Digimon card in your hand. The Digimon this effect DNA digivolved may gain ＜Security A. +1＞ for the turn and attack a player.",
                "【メイン】自分の手札から、「アクィラモン」/「テイルモン」1枚をコストを支払わずに登場できる。その後、自分のデジモン2体で手札のデジモンカードにジョグレス進化できる。ターン終了まで、この効果でジョグレス進化したデジモンは≪Sアタック+1≫を得て、そのデジモンでプレイヤーにアタックできる。",
                "【主要】從我方手牌中，「亞古拉獸」/「迪路獸」1張不需耗費消耗值即可登場。之後，可以將我方2隻數碼寶貝合體進化成手牌中的數碼寶貝卡。在回合結束前，以此效果合體進化的數碼寶貝獲得《S攻擊+1》，並可使用該數碼寶貝攻擊玩家。",
                "【主要】可以从我方的手牌中，不支付费用登场1张“天鹰兽”/“迪路兽”。此后，可以将我方2只数码宝贝合步进化成手牌中的数码宝贝卡牌。直到回合结束为止，通过此效果合步进化成的数码宝贝可以获得《安防攻击+1》效果，并用该数码宝贝攻击玩家。",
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
                "[Security] You may play 1 [Hawkmon] or [Salamon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「ホークモン」/「プロットモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「麻鷹獸」/「小狗獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“麻鹰兽”/“小狗兽”。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_beastly_storm(ctx),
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

    static AQUILAMON: CardDef = CardDef {
        number: "T-AQUI",
        name: "アクィラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GATOMON: CardDef = CardDef {
        number: "T-GATO",
        name: "テイルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DNA-capable Lv.5 hand card (red Lv.4 + yellow Lv.4) — Silphymon-shaped.
    static SILPHYMON: CardDef = CardDef {
        number: "T-SILP",
        name: "シルフィーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static HAWKMON: CardDef = CardDef {
        number: "T-HAWK",
        name: "ホークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
            &CARD, &AQUILAMON, &GATOMON, &SILPHYMON, &HAWKMON, &RED4, &YELLOW4,
        ])
    }

    // §B-3b: the DNA half runs on the board AFTER the play — the just-played [Aquilamon]
    // is an ORDINARY field source (no predicted iid), and the Silphymon is taken from its real
    // post-play hand index. It ends up as a digivolution card of the fusion result.
    #[test]
    fn the_just_played_digimon_is_a_real_dna_source() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-Y4")); // the yellow Lv.4 partner
        g.players[0].battle.push(inst(2, "T-HAWK")); // §4-22 red presence; a Lv.3, not a DNA source
        g.players[0].hand = vec!["BT16-091".into(), "T-AQUI".into(), "T-SILP".into()];
        g.players[0].deck = vec!["T-R4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SILP",
                    &["T-AQUI", "T-Y4"],
                )),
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
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SILP"))
            .expect("the DNA digivolved Silphymon");
        assert!(
            dna.stack().iter().any(|x| x == "T-AQUI"),
            "the just-played [Aquilamon] was one of the fusion sources, got {:?}",
            dna.stack()
        );
        assert!(
            crate::has_keyword(c, &reg, dna.iid, Property::SecurityAttack(1)),
            "the result — identified after the fusion — gained ＜Security A. +1＞"
        );
    }

    // [Main] Q2690: skip the play, DNA digivolve 2 in-play Digimon into Silphymon, gain ＜SecA+1＞ +
    // attack a player.
    #[test]
    fn main_dna_then_gain_secattack_and_attack_player() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-R4")); // red Lv.4 source
        g.players[0].battle.push(inst(2, "T-Y4")); // yellow Lv.4 source
        g.players[0].hand = vec!["BT16-091".into(), "T-SILP".into()];
        g.players[0].deck = vec!["T-R4".into(); 3]; // DNA digivolve draws 1
        let sec_before = g.players[1].security.len();
        g.players[1].security = vec!["T-R4".into(), "T-R4".into()]; // opponent security to attack into
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Q2690: no [Aquilamon]/[Gatomon] in hand → the play gate is skipped, so the only
                // YesNo gates are the DNA gate then the gain+attack gate — accept both.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the hand Silphymon target + the two field sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SILP",
                    &["T-R4", "T-Y4"],
                )),
                // The player-only granted attack executes directly (no target choice); any security-
                // check decisions it raises are resolved by the catch-all below.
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
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SILP"))
            .expect("DNA digivolved Silphymon on the field");
        // ＜SecA+1＞ was granted for the turn.
        assert!(
            crate::has_keyword(c, &reg, dna.iid, Property::SecurityAttack(1)),
            "the DNA result gained ＜Security A. +1＞"
        );
        // The player-attack checked the opponent's security (one security card removed by the attack).
        assert!(
            c.players[1].security.len() < sec_before + 2,
            "the granted attack hit the player's security"
        );
    }

    // Q2689: play a Digimon WITHOUT DNA digivolving → no gain/attack clause (it needs a DNA result).
    #[test]
    fn main_play_without_dna() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        // §4-22: the Red/Yellow Option needs a red AND a yellow field card to be USABLE.
        g.players[0].battle.push(inst(1, "T-R4")); // red field card (colour requirement)
        g.players[0].battle.push(inst(2, "T-Y4")); // yellow field card (colour requirement)
        g.players[0].hand = vec!["BT16-091".into(), "T-GATO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Accept the play gate; with no DNA-capable hand card (only Gatomon) no DNA gate appears.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play Gatomon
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GATO")),
            "Gatomon played for free (no DNA)"
        );
    }

    // [Security]: play a [Hawkmon]/[Salamon] for free, then add this card to hand.
    #[test]
    fn security_plays_and_adds_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-AQUI")); // p1 attacker
        g.players[0].hand = vec!["T-HAWK".into()];
        g.players[0].security = vec!["BT16-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HAWK")),
            "a [Hawkmon] played for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT16-091".to_string()),
            "the Option added to hand"
        );
    }

    // A DNA the breeding lock (BT13-007) refuses reports no instance: "the Digimon this effect DNA
    // digivolved" is nobody, so neither ＜Security A. +1＞ nor the attack is offered.
    #[test]
    fn a_dna_that_did_not_happen_grants_and_attacks_with_nobody() {
        let reg = Registry::new(vec![
            &CARD,
            &AQUILAMON,
            &GATOMON,
            &SILPHYMON,
            &HAWKMON,
            &RED4,
            &YELLOW4,
            &crate::cards::card_bt13_007::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-R4"));
        g.players[0].battle.push(inst(2, "T-Y4"));
        g.players[0].breeding.push(inst(20, "BT13-007")); // "[Your Turn] All of your Digimon can't digivolve."
        g.players[0].hand = vec!["BT16-091".into(), "T-SILP".into()];
        g.players[0].deck = vec!["T-R4".into(); 3];
        g.players[1].security = vec!["T-R4".into(), "T-R4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut yes_no = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_no += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_no += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SILP",
                    &["T-R4", "T-Y4"],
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SILP")),
            "the lock refused the DNA digivolution"
        );
        assert_eq!(
            yes_no, 0,
            "no secondary DNA gate and no reward for a failed fusion"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "nobody attacked the player's security"
        );
    }
    #[test]
    fn cross_zero_dna_has_one_optional_gain_and_player_attack_bundle() {
        for accept in [false, true] {
            let reg = registry();
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 100;
            g.players[0].battle = vec![inst(1, "T-R4"), inst(2, "T-Y4")];
            g.players[0].hand = vec!["BT16-091".into(), "T-SILP".into()];
            g.players[0].deck = vec!["T-R4".into(); 3];
            g.players[1].security = vec!["T-R4".into(); 2];
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(action);
            let mut gates = 0;
            for _ in 0..12 {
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
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        gates += 1;
                        if gates == 1 {
                            assert_eq!(e.game().memory, -1);
                            assert_eq!(e.game().players[0].battle.len(), 1);
                        }
                        Answer::Bool(accept)
                    }
                    DecisionKind::ChooseGrouped {
                        options, groups, ..
                    } => dna_grouped_answer(&options, &groups, "T-SILP", &["T-R4", "T-Y4"]),
                    kind => panic!("unexpected decision: {kind:?}"),
                };
                r = e.answer_choice(answer);
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(gates, 1, "only the combined no-target reward keeps a gate");
            let c = e.committed();
            assert_eq!(c.memory, -1);
            assert_eq!(c.players[1].security.len(), if accept { 0 } else { 2 });
            assert!(c.players[0].battle[0].stack().contains(&"T-SILP".into()));
            assert_eq!(c.players[0].battle[0].suspended, accept);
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
        g.players[1].battle.push(inst(1, "T-AQUI"));
        g.players[0].hand = vec!["T-HAWK".into()];
        g.players[0].security = vec!["BT16-091".into()];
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
            vec!["T-HAWK".to_string(), "BT16-091".to_string()]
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
        g.players[1].battle.push(inst(1, "T-AQUI"));
        g.players[0].hand = vec!["T-HAWK".into()];
        g.players[0].security = vec!["BT16-091".into()];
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
            vec!["T-HAWK".to_string(), "BT16-091".to_string()]
        );
        assert!(c.players[0].security.is_empty());
        assert!(c.players[0].trash.is_empty());
    }
}
