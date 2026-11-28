//! EX7-059 BeelStarmon ACE（ベルスターモンACE） — Digimon / Purple / Lv.6 / DP 11000 / play 6 / Mega / Virus /
//!   [Wizard]/[Three Musketeers].
//! Digivolve (standard): Purple Lv.5: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Three Musketeers] in text: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] Return 1 Option card from your trash to the hand. Then, you may use
//!     1 [Three Musketeers] trait Option card from your hand without paying the cost.
//!   [When Attacking] [Once Per Turn] By trashing 1 Option card from this Digimon's digivolution
//!     cards, you may use 1 [Three Musketeers] trait Option card from your hand without paying the cost.
//! [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! - This card carries the [Three Musketeers] trait, so it is itself a [3M]-in-text card — a valid
//!   source for the special-dv "Lv.5 w/[3M] in text" line.
//!
//! - effect[3] `[When Attacking][Once Per Turn]`: "By trashing 1 Option from THIS Digimon's dv cards"
//!   is a §15-7 COST — if no Option under this Digimon (unpayable) the whole clause is skipped;
//!   §15-7-4 puts a labeled gate on the pay, then trash the chosen own-dv Option, then a gated
//!   free-use of 1 [3M] Option from hand.
//!
//! - properties: ＜Overflow (-4)＞ (§4-19 ACE).
//!
//! References: Q1494, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_059::ATTACK_TRASH_GATE;
use crate::decision::prompt::catalog::ex7_059::RETURN_OPT_PICK;
use crate::decision::prompt::catalog::ex7_059::TRASH_COST_PICK;
use crate::decision::prompt::catalog::ex7_059::USE_OPT_PICK;

/// A [Three Musketeers] trait Option card (the free-use target).
fn musketeer_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_059::TRAIT_EXACT_1.matches(&d)
}

/// A gated optional "use 1 [3M] Option from your HAND free" — pushes the `Op::UseOptionFree` when the
/// player opts in and a candidate exists. Shared by both bodies.
fn maybe_use_3m_option(ctx: &Ctx, ops: &mut Vec<Op>) -> Result<(), NeedDecision> {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(musketeer_option) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(());
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    if let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &USE_OPT_PICK)?
        .first()
        && let Some((hand_index, _)) = cands.get(pos)
    {
        ops.push(Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(*hand_index),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false, // §4-22 colour still binds (only the cost is waived)
        });
    }
    Ok(())
}

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX7-059");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: return 1 Option from trash to hand, then may use 1 [3M] Option
/// from hand free.
fn return_option_then_use(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // (1) "Return 1 Option card from your trash to the hand." — mandatory; skipped when the trash has
    //     no Option. Collapses to a direct return when exactly one Option is in trash.
    let trash_opts: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| d.is_option_card()))
        .map(|(i, _)| i)
        .collect();
    if !trash_opts.is_empty() {
        let idx = match trash_opts.as_slice() {
            [only] => *only,
            _ => {
                let cards: Vec<CardId> = trash_opts
                    .iter()
                    .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                    .collect();
                let Some(&pos) = ctx
                    .pick_from_cards_prompt(cards, 1, 1, &RETURN_OPT_PICK)?
                    .first()
                else {
                    return Ok(Outcome::Nothing);
                };
                match trash_opts.get(pos) {
                    Some(&i) => i,
                    None => return Ok(Outcome::Nothing),
                }
            }
        };
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![idx],
        });
    }
    // (2) "Then, you may use 1 [3M] Option from your hand" — on the hand the return left (Q1494),
    //     so the Option it just returned is an ordinary candidate.
    if ops.is_empty() {
        return use_step(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| use_step(ctx)))
}

/// Step 2 of both bodies: the gated optional free use, as an `Outcome`.
fn use_step(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    maybe_use_3m_option(ctx, &mut ops)?;
    Ok(ops_or_nothing(ops))
}

/// `[When Attacking][Once Per Turn]`: by trashing 1 Option from THIS Digimon's dv cards, may use 1
/// [3M] Option from hand free.
static ATTACKING_TRASH_THEN_USE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ATTACK_TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
        accept: Some(|d| d.is_option_card()),
        count: CostCardCount::Exact(1),
        prompt: &TRASH_COST_PICK,
        auto_all: true,
    }),
    benefit: &EffectStage::Process(|ctx, _input| use_step(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "EX7-059",
    name: "ベルスターモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Three Musketeers] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::THREE_MUSKETEERS],
    also_named: &["ベルスターモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Return 1 Option card from your trash to the hand. Then, you may use 1 [Three Musketeers] trait Option card from your hand without paying the cost.",
                "【登場時】【進化時】自分のトラッシュから、オプションカード1枚を手札に戻す。その後、自分の手札から、特徴に「三銃士」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【登場時】【進化時】從我方廢卡區中，將1張行動卡放回手牌。之後，從我方手牌中，1張擁有「三槍手」特徵的行動卡不需耗費消耗值即可使用。",
                "【登场时】【进化时】从我方的废弃区中，将1张选项卡牌放回到手牌中。此后，可以从我方的手牌中，不支付费用使用1张拥有“三枪手”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By trashing 1 Option card from this Digimon's digivolution cards, you may use 1 [Three Musketeers] trait Option card from your hand without paying the cost.",
                "【アタック時】[ターンに1回]このデジモンの進化元から、オプションカード1枚を破棄することで、自分の手札から、特徴に「三銃士」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【攻擊時】［每回合1次］從此數碼寶貝的進化元中，廢除1張行動卡，從我方手牌中，1張擁有「三槍手」特徵的行動卡不需耗費消耗值即可使用。",
                "【攻击时】[每回合1次]可丢弃此数码宝贝进化源中的1张选项卡牌，并可以从我方的手牌中，不支付费用使用1张拥有“三枪手”特征的选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_option_then_use(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_option_then_use(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &ATTACKING_TRASH_THEN_USE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static M_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Musketeer Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plain Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &M_OPT, &PLAIN_OPT, &LV5, &OPP, &SEC_TAMER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-LV5".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    // [On Play]: return the Option from trash to hand, then (gated) use a [3M] Option from hand for
    // free — the free use pays nothing, which is what separates it from a normal §9-1 use.
    #[test]
    fn on_play_returns_option_then_uses_3m_free() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 6
        g.players[0].hand = vec!["EX7-059".into(), "T-MOPT".into()];
        g.players[0].trash = vec!["T-POPT".into()]; // exactly one Option in trash → auto-return
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-POPT".to_string()],
            "the trash Option came back to hand and the [3M] one was spent"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-MOPT".to_string()],
            "the used Option is in the trash (§9-1-5)"
        );
        assert_eq!(
            c.memory,
            9 - 6,
            "only BeelStarmon's play cost — the Option use was free"
        );
    }

    // Q1494: "Then" resolves after the return, so the [3M] Option the return just brought back is
    // itself a use candidate — the hand held none before it.
    #[test]
    fn the_returned_option_is_itself_a_use_candidate() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].hand = vec!["EX7-059".into()]; // nothing usable in hand yet
        g.players[0].trash = vec!["T-MOPT".into()]; // the [3M] Option comes back and is used
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the returned Option was used, not left in hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-MOPT".to_string()],
            "the used Option is back in the trash (§9-1-5)"
        );
        assert_eq!(c.memory, 9 - 6, "the use itself was free");
    }

    // Declining the gate returns the Option but uses nothing.
    #[test]
    fn on_play_declined_gate_keeps_the_3m_option() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].hand = vec!["EX7-059".into(), "T-MOPT".into()];
        g.players[0].trash = vec!["T-POPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![])],
        );
        let c = e.committed();
        let mut hand = c.players[0].hand.clone();
        hand.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(hand, vec!["T-MOPT".to_string(), "T-POPT".to_string()]);
        assert!(c.players[0].trash.is_empty());
    }

    // The same body on the [When Digivolving] side (the plain purple Lv.5 line, cost 3).
    #[test]
    fn when_digivolving_returns_option_then_uses_3m_free() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].hand = vec!["EX7-059".into(), "T-MOPT".into()];
        g.players[0].trash = vec!["T-POPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-MOPT".to_string()],
            "the [3M] Option was used for free"
        );
        assert_eq!(c.memory, 9 - 3, "the purple Lv.5 line");
    }

    // [When Attacking][OPT]: the §15-7 cost is trashing an Option from THIS Digimon's digivolution
    // cards; paying it opens the same free [3M] Option use.
    #[test]
    fn attacking_trashes_dv_option_then_uses_3m_free() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-POPT", "EX7-059"]));
        g.players[0].hand = vec!["T-MOPT".into()];
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            // The §15-7-4 cost gate, then the "use a [3M] Option" gate, then the Option pick.
            &[
                Answer::Indices(vec![0]), // Pay by trashing the stored Option.
                Answer::Indices(vec![0]), // Use the Option from hand.
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["EX7-059".to_string()]),
            "the digivolution Option paid the cost"
        );
        let mut trash = c.players[0].trash.clone();
        trash.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(
            trash,
            vec!["T-MOPT".to_string(), "T-POPT".to_string()],
            "the cost Option and the used [3M] Option both ended in the trash"
        );
        assert_eq!(c.memory, 3, "the Option use was free");
    }

    // §15-7-4: trashing a digivolution Option is the player's choice — declining the labeled gate
    // keeps it buried and uses nothing.
    #[test]
    fn declining_the_attack_gate_keeps_the_dv_option() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-POPT", "EX7-059"]));
        g.players[0].hand = vec!["T-MOPT".into()];
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt.processing_label.as_ref() == Some(ATTACK_TRASH_GATE.text())
            {
                saw_gate = true;
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ATTACK_TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the dv-Option trash cost was offered as a gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["T-POPT".to_string(), "EX7-059".to_string()]),
            "declined → the digivolution Option stays put"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-MOPT".to_string()],
            "declined → nothing was used"
        );
    }

    // No Option under this Digimon → the §15-7 cost is unpayable, so the whole clause is skipped and
    // nothing about it is asked.
    #[test]
    fn attacking_skips_without_dv_option() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-LV5", "EX7-059"]));
        g.players[0].hand = vec!["T-MOPT".into()];
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-MOPT".to_string()]);
        assert!(c.players[0].trash.is_empty());
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks, BeelStarmon ACE comes out of the
    // hand onto one of your Digimon for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-LV5"])); // the blast source
        g.players[0].hand = vec!["EX7-059".into()];
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            // Nothing in trash and nothing left in hand, so the resulting [When Digivolving] has
            // neither an Option to return nor one to use — no further question.
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX7-059"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }
    #[test]
    fn option_trash_payment_rejects_a_guarded_card_and_preserves_its_slot() {
        let reg = Registry::new(vec![
            &CARD,
            &PLAIN_OPT,
            &SEC_TAMER,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let mut game = base_game();
        game.memory = 3;
        game.players[0]
            .battle
            .push(inst(1, &["BT9-109", "T-POPT", "EX7-059"]));
        game.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            if matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseCards { .. }
            ) {
                break;
            }
            let answer = match decision.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(
                    decision
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(decision.prompt.label.as_ref())
                        == Some(&ATTACK_TRASH_GATE),
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(
            engine.decision().unwrap().prompt.untrashable_options,
            vec![0]
        );
        engine = Engine::restore(engine.snapshot(), &reg);
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut result = engine.answer_choice(Answer::Indices(vec![1]));
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            if engine
                .decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                result = engine.resume(Answer::Optional(None));
                continue;
            }
            result = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    engine.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            ["BT9-109", "EX7-059"]
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "T-POPT")
        );
    }
}
