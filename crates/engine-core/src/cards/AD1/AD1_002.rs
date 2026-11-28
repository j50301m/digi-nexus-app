//! AD1-002 Aldamon（アルダモン） — Digimon / Red / Lv.5 / DP 8000 / play cost 8 / Hybrid / Variable / [Wizard].
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] [Takuya Kanbara] w/2 or more [Hybrid] trait
//!           cards under: Cost 3
//!         ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!         [When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this
//!           Digimon.
//!         [End of Attack] [On Deletion] You may trash 1 [Hybrid] or [Ten Warriors] trait card from
//!           your hand. If this effect trashed, ＜Draw 2＞. Then, you may play 1 red, blue or green
//!           Tamer card with inherited effects from your hand or trash without paying the cost.
//! Inherited: [Your Turn] This Digimon gets +4000 DP.
//! Security: (none)
//!
//! Q&A references: Q6052, Q6903, Q6904, Q6905, Q6906.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_002::DELETE_PICK;

use crate::decision::prompt::catalog::ad1_002::PLAY_PICK;
use crate::decision::prompt::catalog::ad1_002::TRASH_PICK;

/// "[Hybrid] trait card" — the ＜Hybrid＞ FORM counts as the trait (BT18-018 idiom).
fn is_hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_002::TRAIT_EXACT_1.matches(&d)
}

/// "[Hybrid] or [Ten Warriors] trait card" (BT7-088 idiom + the form read).
fn hybrid_or_ten_warriors(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_002::TRAIT_EXACT_1.matches(&d)
        || (crate::card_query::catalog::ad1_002::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ad1_002::TRAIT_EXACT_2.matches(&d))
}

/// "red, blue or green Tamer card with inherited effects".
fn rbg_tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Red | Color::Blue | Color::Green))
        && has_inherited_effects(d)
}

/// `[When Digivolving]` (mandatory): delete 1 opponent Digimon with DP ≤ this Digimon's DP.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dp = ctx.dp(&me);
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(dp), false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[End of Attack]` / `[On Deletion]` (shared run). Step 1: optional trash-1-hybrid → ＜Draw 2＞.
/// The continuation (Q6052: even without the trash) is the optional free play of 1 R/B/G Tamer
/// with inherited effects, read from the hand and trash after the trash and the draw applied.
fn end_of_attack_or_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Part 1: "You may trash 1 [Hybrid] or [Ten Warriors] trait card from your hand. If this
    // effect trashed, ＜Draw 2＞." — labeled gate, then a mandatory labeled pick.
    let trash_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(hybrid_or_ten_warriors))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if trash_cands.is_empty() {
        return play_tamer_from_hand_or_trash(ctx);
    }
    let opts: Vec<CardId> = trash_cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(i, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &TRASH_PICK)?
        .first()
        .and_then(|&j| trash_cands.get(j))
    else {
        return play_tamer_from_hand_or_trash(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: vec![i],
        }],
        |ctx, applied| {
            if applied.count(0) == 0 {
                return play_tamer_from_hand_or_trash(ctx);
            }
            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 2,
                }],
                |ctx, _| play_tamer_from_hand_or_trash(ctx),
            ))
        },
    ))
}

/// Part 2 (Q6052: runs regardless of part 1): "you may play 1 red, blue or green Tamer card with
/// inherited effects from your hand or trash without paying the cost." The candidates are the hand
/// and trash as they stand when this step resolves (§15-8-3-7) — after part 1 the drawn cards are
/// in the hand and the trashed card is in the trash.
fn play_tamer_from_hand_or_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (j, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(rbg_tamer_with_inherited) {
            cands.push((Zone::Hand, j, c.clone()));
        }
    }
    for (t, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(rbg_tamer_with_inherited) {
            cands.push((Zone::Trash, t, c.clone()));
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zones: Vec<CardZone> = cands
        .iter()
        .map(|(z, ..)| match z {
            Zone::Trash => CardZone::Trash,
            _ => CardZone::Hand,
        })
        .collect();
    let Some((zone, index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-002",
    name: "アルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    // SDC: onto a [Takuya Kanbara] with ≥2 [Hybrid]-trait under-cards, memory cost 3 (the Tamer is
    // treated as the Lv.4 source; the fixed-Memory arm never reads `level`).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 4,
        },
        names: &["神原拓也"],

        cost: SpiritCost::Memory(3),
        min_under_cards: 2,
        under_pred: Some(is_hybrid_card),
        ..SpiritEvolution::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    properties: &[Property::Rush],
    effect_texts: &[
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【進化時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [On Deletion]",
                "【アタック終了時】【消滅時】",
                "【攻擊結束時】【消滅時】",
                "【攻击结束时】【消灭时】",
            )),
            text: PromptText::new(
                "[End of Attack] [On Deletion] You may trash 1 [Hybrid] or [Ten Warriors] trait card from your hand. If this effect trashed, ＜Draw 2＞. Then, you may play 1 red, blue or green Tamer card with inherited effects from your hand or trash without paying the cost.",
                "【アタック終了時】【消滅時】自分の手札から、特徴に「ハイブリッド体」/「十闘士」を持つカード1枚を破棄できる。この効果で破棄したなら、≪2ドロー≫。その後、自分の手札/トラッシュから、進化元効果を持つ赤/青/緑のテイマーカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】【消滅時】從我方手牌中，可以廢除1張擁有「混合體」/「十鬥士」特徵的卡片。若因此效果廢除卡片，《2抽》。之後，從我方手牌/廢卡區中，1張持有進化元效果紅色/藍色/綠色的馴獸師卡不需耗費消耗值即可登場。",
                "【攻击结束时】【消灭时】可以从我方的手牌中，丢弃1张拥有“混合体”/“十斗士”特征的卡牌。若通过此效果丢弃了卡牌，则《抽2张卡》。此后，可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的红色/蓝色/绿色驯兽师卡牌。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_or_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    fn noop_run(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Nothing)
    }
    // A Tamer WITH inherited effects (both an inherited Effect and an inherited Persistent, so
    // either `has_inherited_effects` read accepts it) — the part-2 play target.
    static TAMER_INH: CardDef = CardDef {
        number: "T-TI",
        name: "Inheritamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| noop_run(ctx),
            },
        )],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_pctx| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TAKUYA, &HYBRID, &TAMER_INH, &OPP, &OPP_SMALL, &FILL,
        ])
    }

    // SDC: spirit digivolve onto a [Takuya Kanbara] with ≥2 [Hybrid] under-cards for memory 3;
    // the [When Digivolving] deletes an opponent Digimon with DP ≤ 8000 (equal qualifies).
    #[test]
    fn spirit_digivolve_from_takuya_two_hybrids_cost_3_deletes_opponent() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HY", "T-HY", "T-TK"]));
        g.players[0].hand = vec!["AD1-002".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // 8000 DP = "as much or less" boundary
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![20])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("AD1-002"),
            "Aldamon spirit-evolved onto the [Takuya Kanbara] (≥2 [Hybrid] under)"
        );
        assert_eq!(c.memory, 5, "fixed spirit cost 3 paid (8 → 5)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "[When Digivolving] deleted the 8000-DP opponent (DP equal to this Digimon qualifies)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the §8-1-3 digivolution bonus draw happened (Q6904)"
        );
    }

    // Q6905: ＜Rush＞ lets Aldamon attack the very turn its Takuya was played.
    #[test]
    fn q6905_rush_allows_attack_the_turn_the_tamer_was_played() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        let mut takuya = inst(1, &["T-HY", "T-HY", "T-TK"]);
        takuya.played_this_turn = true;
        takuya.entered_turn = 9; // played THIS turn
        g.players[0].battle.push(takuya);
        g.players[0].hand = vec!["AD1-002".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
            "＜Rush＞ permits an attack the turn the digivolution source entered (Q6905)"
        );
    }

    // [End of Attack]: trash a [Hybrid] from hand → ＜Draw 2＞ → play the Tamer-with-inherited from
    // the trash for free.
    #[test]
    fn end_of_attack_trash_hybrid_draw_2_then_play_tamer_from_trash_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-002"])); // entered_turn 0 → may attack
        g.players[0].hand = vec!["T-HY".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TI".into()];
        g.players[1].battle.push({
            let mut i = inst(20, &["T-OS"]); // 3000 DP — Aldamon wins the battle
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // both yes/no gates: opt in
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|c| c == "T-HY"),
            "the [Hybrid] hand card was trashed"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string(), "T-FILL".to_string()],
            "＜Draw 2＞ (deck tail) replaced the trashed hand card"
        );
        assert_eq!(c.players[0].deck.len(), 1, "exactly 2 cards drawn");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI")),
            "the Tamer with inherited effects was played from the trash for free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 3000-DP defender lost the battle"
        );
    }

    // Q6052: declining the trash still offers the "then" Tamer play (no draw happens).
    #[test]
    fn q6052_then_part_runs_without_trashing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-002"]));
        g.players[0].hand = vec!["T-HY".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TI".into()];
        g.players[1].battle.push({
            let mut i = inst(20, &["T-OS"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(
                    if label == Some(TRASH_PICK.text().clone()) {
                        vec![]
                    } else {
                        vec![0]
                    },
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-HY".to_string()],
            "nothing trashed, nothing drawn"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "no ＜Draw 2＞ without the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI")),
            "the then-part Tamer play still resolved without trashing (Q6052)"
        );
    }

    // The "then" part reads the hand AFTER the trash and the ＜Draw 2＞ applied — a Tamer
    // with inherited effects that was the deck top (drawn by part 1) is offered from the HAND and
    // played from there (nothing in the trash qualifies here). Revert-sensitive against any read
    // of the pre-draw hand / a deck-top guess.
    #[test]
    fn then_part_plays_the_tamer_drawn_by_part_1_from_the_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-002"]));
        g.players[0].hand = vec!["T-HY".into()];
        // Deck TAIL is drawn first: ＜Draw 2＞ brings T-TI then T-FILL into the hand.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-TI".into()];
        g.players[0].trash = vec!["T-FILL".into()]; // no Tamer in the trash
        g.players[1].battle.push({
            let mut i = inst(20, &["T-OS"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut play_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    if d.prompt.label == Some(PLAY_PICK.text().clone()) {
                        play_options = Some(options.clone());
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // both yes/no gates: opt in
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|c| c == "T-HY"),
            "the [Hybrid] hand card was trashed"
        );
        // The play pick offered exactly the drawn Tamer (read from the post-draw hand); a forced
        // single candidate still prompts, so the options are observable.
        assert_eq!(
            play_options,
            Some(vec!["T-TI".to_string()]),
            "the Tamer drawn by ＜Draw 2＞ was offered from the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI")),
            "the drawn Tamer was played for free"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "the other drawn card stays in hand; the played Tamer left it"
        );
        assert_eq!(c.players[0].deck.len(), 1, "exactly 2 cards drawn");
    }

    // Inherited [Your Turn] +4000 DP — active only on the carrier controller's turn.
    #[test]
    fn inherited_your_turn_plus_4000_dp() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["AD1-002", "T-HY"])); // Aldamon buried under a 5000 top
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "5000 + inherited 4000 on your turn"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no inherited boost on the opponent's turn"
        );
    }

    // [On Deletion]: the deletion side of the shared handler — Aldamon dies in battle (p1's
    // bigger attacker on p1's turn) and the `[On Deletion]` box (not `[End of Attack]`) fires the
    // same trash-Hybrid/draw-2/play-Tamer sequence for its controller (p0, the owner).
    #[test]
    fn on_deletion_trash_hybrid_draw_2_then_play_tamer_from_trash_free() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000), // beats Aldamon's 8000 (no inherited bonus on the opponent's turn)
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HYBRID, &TAMER_INH, &FILL, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1 is the attacker
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // negative = p1's (the turn player's) side of the p0 axis
        g.next_iid = 30;
        let mut aldamon = inst(1, &["AD1-002"]);
        aldamon.suspended = true; // must be rested to be a legal attack target
        g.players[0].battle.push(aldamon);
        g.players[0].hand = vec!["T-HY".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-TI".into()];
        g.players[1].battle.push(inst(20, &["T-BIG"])); // entered_turn 0 != turn_count 5, may attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // both yes/no gates: opt in
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Aldamon was deleted in battle"
        );
        assert!(
            c.players[0].trash.iter().any(|c| c == "T-HY"),
            "the [Hybrid] hand card was trashed by the [On Deletion] box"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string(), "T-FILL".to_string()],
            "＜Draw 2＞ (deck tail) replaced the trashed hand card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI")),
            "the Tamer with inherited effects was played from the trash for free"
        );
    }
}
