//! BT22-074 SkullMeramon（デスメラモン） — Digimon / Purple·Red / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Flame]/[CS].
//! Digivolve: Purple/Red Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Flame]/[CS] trait: Cost 3.
//! [Effect]
//!   [Main] [Once Per Turn] By paying 3 cost, delete 1 of your opponent's level 5 or lower Digimon.
//!     If this effect didn't delete, this Digimon gains ＜Security A. +1＞ for the turn. Then, this
//!     Digimon may attack.
//!   [On Deletion] ＜Draw 2＞ and trash 1 card in your hand.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [Flame] or [CS] trait from
//!     your trash without paying the cost.
//! [Security] (none)
//! Q&A: Q4933 — the "then may attack" works EVEN IF no Digimon was deleted. Q4934 — the "by" cost is
//!   all-or-nothing: you must pay the full 3. Q4935 — you can't process the "then" without paying 3.
//!   Q4936 — if the opponent has a ≤Lv.5 Digimon you MUST choose and delete it. Q4937 — choosing a
//!   deletion-IMMUNE ≤Lv.5 Digimon still counts as "didn't delete" → SecA+1. Q6248 — the [Main] can be
//!   activated even with no deletable target.
//!
//! - digivolve: "Purple/Red Lv.4 cost 4" = TWO single-colour OR lines (§4-24); the special condition
//!   "Lv.4 w/[Flame]/[CS]" = TWO single-trait lines cost 3.
//!
//! - effect[1] `[On Deletion]`: ＜Draw 2＞ as step 1, then trash 1 card of the hand it produced.
//!
//! References: §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_074::DELETE_PICK;
use crate::decision::prompt::catalog::bt22_074::MAIN_GATE;
use crate::decision::prompt::catalog::bt22_074::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_074::TRASH_PICK;

/// A ≤Lv.4 Digimon with the [Flame] or [CS] trait (the inherited trash-play target).
fn flame_or_cs_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt22_074::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_074::TRAIT_EXACT_2.matches(&d))
}

/// `[Main][OPT]`: pay 3, delete a ≤Lv.5 opponent Digimon; if the deletion did NOT actually happen
/// (no target, or a chosen target that survived — Q4937), gain SecA+1; then may attack either way.
const MAIN_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the 3 cost is the player's choice — the gate is the run's first question.

        // "By paying 3 cost" — the §15-7 all-or-nothing cost (Q4934).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // "delete 1 of your opponent's level 5 or lower Digimon" — mandatory (Q4936).
            let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
            let target = if targets.is_empty() {
                None
            } else {
                ctx.pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
                    .first()
                    .cloned()
            };
            let Some(t) = target else {
                return Ok(Outcome::Sequence(didnt_delete_tail(me, true)));
            };
            Ok(Outcome::then_sequence(
                vec![Op::Delete { iid: t.clone() }],
                move |_ctx, applied| {
                    // "If this effect didn't delete" — read from the applied report (Q4937: a
                    // chosen but surviving target reads as not deleted) → SecA+1 for the turn.
                    Ok(Outcome::Sequence(didnt_delete_tail(
                        me,
                        !applied.deleted(t),
                    )))
                },
            ))
        }),
    }),
};

/// The tail both delete outcomes share: ＜Security A. +1＞ only when nothing was deleted, then the
/// attack — unconditional once the 3 cost was paid (Q4933/4935).
fn didnt_delete_tail(me: Iid, undeleted: bool) -> Vec<Op> {
    let mut tail = Vec::new();
    if undeleted {
        tail.push(Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        });
    }
    tail.push(Op::EndOfTurnAttack {
        attacker: me,
        suspend: true,
    });
    tail
}

/// `[On Deletion]`: ＜Draw 2＞ as step 1, then trash 1 card of the hand it produced.
fn on_deletion_draw2_trash1(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            if hand.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let pick = ctx
                .pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?
                .first()
                .copied()
                .unwrap_or(0);
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: vec![pick],
            }]))
        },
    ))
}

/// Inherited `[On Deletion][OPT]`: play 1 ≤Lv.4 [Flame]/[CS] Digimon from trash for free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], flame_or_cs_le4, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-074",
    name: "デスメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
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
        // [Special Digivolution Condition] Lv.4 w/[Flame]/[CS]: Cost 3 (OR = two lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["火炎型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::CS],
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
                "[On Deletion] ＜Draw 2＞ and trash 1 card in your hand.",
                "【消滅時】≪2ドロー≫し、自分の手札1枚を破棄する。",
                "【消滅時】《2抽》、廢除我方手牌1張。",
                "【消灭时】《抽2张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By paying 3 cost, delete 1 of your opponent's level 5 or lower Digimon. If this effect didn't delete, this Digimon gains ＜Security A. +1＞ for the turn. Then, this Digimon may attack.",
                "【メイン】[ターンに1回]3コスト支払うことで、Lv.5以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。その後、このデジモンでアタックできる。",
                "【主要】［每回合1次］耗費消耗值3，並消滅對方1隻Lv.5以下的數碼寶貝。若以此效果沒有消滅，在回合結束前，此數碼寶貝獲得《S攻擊+1》。之後，可以使用此數碼寶貝進行攻擊。",
                "【主要】[每回合1次]可支付3费用，并消灭对方1只等级不高于Lv.5的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [Flame] or [CS] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「火炎型」/「CS」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「火焰型」/「CS」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“火炎型”/“CS”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &MAIN_EFFECT_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_draw2_trash1(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: pay 3, delete a ≤Lv.5 opponent Digimon.
    #[test]
    fn main_pays_three_and_deletes() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-074"]));
        g.players[1].battle.push(inst(10, &["T-O5"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the [Main] activation gate
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv.5 opponent Digimon deleted"
        );
        assert_eq!(before - c.memory, 3, "paid 3 cost");
    }

    // [Main] with no target: "didn't delete" → SkullMeramon gains ＜Security A. +1＞.
    #[test]
    fn main_no_target_grants_security_attack() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-074"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the optional attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the [Main] activation gate
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "gained ＜Security A. +1＞ (didn't delete)"
        );
    }

    // §15-7-4: declining the gate pays no memory, deletes nothing and grants nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-074"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 5, "no cost was paid");
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the didn't-delete rider never ran"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "§15-14-1: declining spent no [Once Per Turn] use"
        );
    }

    // Q4937: the only ≤Lv.5 target can't be deleted by effects — the pick is still
    // mandatory (Q4936), the deletion is prevented, and "this effect didn't delete" is read from the
    // applied report ⇒ ＜Security A. +1＞; the "then may attack" tail is still offered (Q4933).
    #[test]
    fn main_grants_security_attack_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-074"]));
        g.players[1].battle.push(inst(10, &["T-IMM"])); // Lv.5 ⇒ forced target, immune
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut picked = false;
        let mut attack_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // The "may attack" tail — decline it.
                DecisionKind::ChooseMode { .. } => {
                    attack_offered = true;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the [Main] activation gate
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            picked,
            "Q4936: the delete pick is mandatory even for an immune target"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(before - c.memory, 3, "paid 3 cost");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Q4937: chosen but not deleted ⇒ ＜Security A. +1＞"
        );
        assert!(
            attack_offered,
            "Q4933: the 'then may attack' tail still runs"
        );
    }

    // A Purple Option that deletes 1 of the controller's OWN Digimon (self-inflicted, to drive
    // [On Deletion] without a battle).
    fn del_own(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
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
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_own(ctx),
        })],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    // [On Deletion] (effect index 1): when the top card is BT22-074 and it's deleted, ＜Draw 2＞
    // then trash 1 hand card.
    #[test]
    fn on_deletion_draws_two_trashes_one() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-074"]));
        g.players[0].hand = vec!["T-DEL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1]), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "SkullMeramon was deleted"
        );
        // Hand: -1 (the Deleter Option itself, spent) +2 (draw) -1 (trash) relative to before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "net hand count: -1 option played +2 drawn -1 trashed"
        );
    }

    // Inherited [On Deletion][OPT] (effect index 2): when the whole stack is deleted, you may play
    // a ≤Lv.4 [Flame]/[CS] Digimon from the trash for free.
    #[test]
    fn inherited_on_deletion_plays_from_trash_free() {
        static FLAME4: CardDef = CardDef {
            number: "T-FL4",
            name: "Flame4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::FLAME],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DELETER, &FLAME4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // SkullMeramon buried under a top card — its inherited [On Deletion] box is live.
        g.players[0].battle.push(inst(1, &["BT22-074", "T-FILL"]));
        g.players[0].hand = vec!["T-DEL".into()];
        g.players[0].trash = vec!["T-FL4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[
                Answer::Iids(vec![1]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the whole stack was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FL4")),
            "the [Flame] Digimon was played from trash for free"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand ＜Draw 2＞ produced. An empty hand over a
    // stocked deck has nothing to trash — the cards about to be drawn are not candidates.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-O5".into(); 4];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT22-074".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_deletion_draw2_trash1(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
