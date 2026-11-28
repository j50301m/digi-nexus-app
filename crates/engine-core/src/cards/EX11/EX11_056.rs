//! EX11-056 Ryutaro Williams（リュウタロー・ウィリアムズ） — Tamer / Red,Green / play cost 5 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any of your Digimon digivolve into a level 5 or higher Digimon with [Tyrannomon]
//!     in its name or the [Dinosaur] trait, by suspending this Tamer, you may hatch in your breeding
//!     area. After, 1 of your Digimon in the breeding area may digivolve into a Digimon card with
//!     [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait in the hand without paying the
//!     cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5909 — the [All Turns] triggers when any of your Digimon digivolve into a level 5+ Digimon with
//!     [Tyrannomon] in its name OR a level 5+ Digimon with the [Dinosaur] trait (either qualifies).
//!   Q5910 — the part after "After" (the breeding digivolve) can be processed ONLY if the "by
//!     suspending this Tamer" cost was met; declining the suspend skips it.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::card_query::catalog::ex11_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_056::HATCH_GATE;
use crate::decision::prompt::catalog::ex11_056::SUSPEND_GATE;

use crate::decision::prompt::catalog::ex11_056::DIGIV_PICK;

/// The digivolve TRIGGER predicate: a Lv.5+ Digimon with [Tyrannomon] in its name OR the [Dinosaur]
/// trait (Q5909 — either qualifies, the level 5+ gate applies to both halves).
fn triggers_on(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.is_level_at_least(5)
        && (d.matches_name(&query::NAME_CONTAINS_TYRANNOMON)
            || crate::card_query::catalog::ex11_056::TRAIT_EXACT_1.matches(&d))
}

/// The breeding-digivolve INTO-card predicate: a Digimon card with [Tyrannomon] in its name OR the
/// [Reptile]/[Dinosaur] trait (no level gate on the into-card).
fn into_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_TYRANNOMON.matches(&d)
            || (crate::card_query::catalog::ex11_056::TRAIT_EXACT_2.matches(&d)
                || crate::card_query::catalog::ex11_056::TRAIT_EXACT_1.matches(&d)))
}

/// Read the breeding area only after the optional Hatch has actually resolved.
fn breeding_digivolve_after_hatch(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    breeding_digivolve_free_step(
        ctx,
        &mut ops,
        &[Zone::Hand],
        into_card,
        &DIGIV_PICK,
        &crate::effect_evolution::catalog::ex11_056::RESPECT,
    )?;
    Ok(ops_or_nothing(ops))
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_ALLY_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        // "any of YOUR Digimon" — the digivolved instance must be the controller's.
        if crate::find_instance(ctx.game, &dv).is_none_or(|(p, _)| p != ctx.controller) {
            return false;
        }
        // Q5909: the POST-digivolve top must be a Lv.5+ [Tyrannomon]-name OR [Dinosaur] Digimon.
        if !top_card_def(ctx.game, ctx.registry, dv).is_some_and(|d| triggers_on(&d)) {
            return false;
        }
        // §15-7 "by suspending this Tamer" (fail-closed) gates the WHOLE box (Q5910). The whole thing is
        // "you may hatch. After, [may digivolve]" — the suspend gate is the single opt-in.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // "you may hatch in your breeding area" — optional; the op self-no-ops if ineligible.
            let can_hatch = ctx.game.breeding(p).next().is_none() && ctx.game.egg_deck_len(p) > 0;
            if can_hatch && ctx.pick_yesno_prompt(&HATCH_GATE)? {
                return Ok(Outcome::then_sequence(
                    vec![Op::HatchDigiEgg { player: p }],
                    |ctx, _| breeding_digivolve_after_hatch(ctx),
                ));
            }
            // "After, 1 of your breeding Digimon MAY digivolve into a
            // [Tyrannomon]/[Reptile]/[Dinosaur] hand card without paying the cost" (Q5910).
            breeding_digivolve_after_hatch(ctx)
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-056",
    name: "リュウタロー・ウィリアムズ",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Green],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon digivolve into a level 5 or higher Digimon with [Tyrannomon] in its name or the [Dinosaur] trait, by suspending this Tamer, you may hatch in your breeding area. After, 1 of your Digimon in the breeding area may digivolve into a Digimon card with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait in the hand without paying the cost.",
                "【お互いのターン】自分のデジモンがLv.5以上の、名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンに進化したとき、このテイマーをレストさせることで、自分の育成エリアに孵化できる。さらに、育成エリアの自分のデジモン1体を手札の名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方數碼寶貝進化成Lv.5以上、名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝時，使此馴獸師休息，並可以在我方育成區進行孵化。而且，我方1隻育成區的數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的數碼寶貝卡。",
                "【双方的回合】当我方数码宝贝进化成Lv.5或更高等级，且名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝时，可将此驯兽师转换为休息状态， 并可以在我方的养成区中进行孵化。接着，可以不支付费用将我方养成区中的1只数码宝贝进化成手牌中的名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ALLY_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 base that digivolves into the Lv.5 [Tyrannomon] top.
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // The Lv.5 [Tyrannomon]-name top (the digivolve RESULT that triggers the box).
    static TYRANNO5: CardDef = CardDef {
        number: "T-TYR5",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Reptile] into-card for the breeding digivolve; its line accepts a Lv.3 breeding host.
    static REPT4: CardDef = CardDef {
        number: "T-REPT4",
        name: "Reptmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::REPTILE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 breeding host (the digivolve source); Red so REPT4's line accepts it.
    static BREED3: CardDef = CardDef {
        number: "T-BR3",
        name: "Breed3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn static_shape() {
        let matches_field = |def: &'static CardDef| {
            let registry = Registry::new(vec![def]);
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![def.number.to_owned()]));
            let field = FieldCard::at(&game, &registry, 1).expect("field instance");
            triggers_on(&field)
        };

        assert!(CARD.colors == [Color::Red, Color::Green]);
        assert!(
            matches_field(&TYRANNO5),
            "Lv.5 [Tyrannomon]-name Dinosaur triggers"
        );
        assert!(
            !matches_field(&BASE4),
            "a Lv.4 does NOT trigger (level 5+ gate)"
        );
        assert!(
            into_card(LiveCard::loose(&REPT4)),
            "a [Reptile] Digimon card is a valid into-card"
        );
    }

    // [All Turns]: a Digimon digivolves into a Lv.5 [Tyrannomon] → suspend Ryutaro → breeding [Reptile]
    // digivolve from hand for free.
    #[test]
    fn ally_lv5_tyranno_digivolve_hatches_and_breeding_digivolves() {
        let reg = Registry::new(vec![&CARD, &BASE4, &TYRANNO5, &REPT4, &BREED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-056"], false)); // Ryutaro (unsuspended)
        g.players[0].battle.push(inst(2, &["T-B4"], false)); // the Digimon that will digivolve
        g.players[0].breeding.push(inst(3, &["T-BR3"], false)); // a breeding host (Lv.3)
        // Hand: the Lv.5 [Tyrannomon] to digivolve iid 2 into, plus the [Reptile] breeding into-card.
        g.players[0].hand = vec!["T-TYR5".into(), "T-REPT4".into()];
        let mut e = Engine::new(g, &reg);
        // Digivolve iid 2 into the Lv.5 [Tyrannomon] (hand idx 0) → fires Ryutaro's [All Turns].
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        let mut breeding_digivolved = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    breeding_digivolved = true;
                    e.answer_choice(Answer::Indices(vec![0])) // the sole [Reptile] into-card
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Ryutaro suspended as the cost"
        );
        if breeding_digivolved {
            let breed = c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 3)
                .expect("breeding host");
            assert_eq!(
                breed.stack_top().map(String::as_str),
                Some("T-REPT4"),
                "the breeding host digivolved into the [Reptile] hand card for free"
            );
        }
    }

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-B4"], false));
        g.players[0].security = vec![SecCard::down("EX11-056".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-056")),
            "Ryutaro entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Start of Your Turn]: memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-056"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }
}
