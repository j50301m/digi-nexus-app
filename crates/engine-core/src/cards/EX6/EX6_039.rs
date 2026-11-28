//! EX6-039 Kurisarimon（クリサリモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Unknown /
//!   [Unidentified].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect]
//!   When this card would be played from the hand, by deleting 1 of your Digimon with the
//!     [Unidentified] trait, reduce the play cost by 3.
//!   [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 3 or less.
//! [Inherited]
//!   [On Deletion] If this Digimon had the [Unidentified] trait, you may play 1 [Diaboromon] token
//!     without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//! [Security] (none)
//!
//! References: §16-10, §7-1.

use crate::card_query::catalog::ex6_039 as query;
use crate::cards::prelude::*;

/// The [Diaboromon] token registry key (`cards/EX6/EX6_DiaboromonToken.rs`).
const DIABOROMON_TOKEN: &str = "EX6-DiaboromonToken";

use crate::decision::prompt::catalog::ex6_039::DELETE_TARGET;
use crate::decision::prompt::catalog::ex6_039::PLAY_TOKEN_GATE;
use crate::decision::prompt::catalog::ex6_039::REDUCE_GATE;
use crate::decision::prompt::catalog::ex6_039::REDUCE_PICK;

/// A card whose effective traits contain [Unidentified].
fn is_unidentified(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex6_039::PRINTED_1.matches(&d)
}

/// `When::WouldBePlayed` (self-card hand window): delete 1 of your [Unidentified] Digimon → −3.
static WOULD_BE_PLAYED_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != CARD.number {
            return false;
        }
        // Candidates = your field Digimon whose top card has the [Unidentified] trait.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .is_some_and(|d| is_unidentified(&d))
                    })
                    .collect()
            },
            read: None,
            prompt: &REDUCE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(3)),
    }),
};

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with play cost ≤3.
fn delete_low_cost(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(3),
            false,
            &DELETE_TARGET,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// Inherited `[On Deletion]`: if the deleted carrier had the [Unidentified] trait, optionally play 1
/// [Diaboromon] token free. `ctx.self_iid` is `None` here — read the effective facts before deletion + owner off
/// `Event::Deleted` (§15-3-4 controller = owner).
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    if !ctx
        .acting_card_facts()
        .is_some_and(|facts| facts.matches_trait(&query::PRINTED_1))
    {
        return Ok(Outcome::Nothing);
    }
    if ctx.registry.get(DIABOROMON_TOKEN).is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: DIABOROMON_TOKEN.to_string(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-039",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 3 or less.",
                "【登場時】【進化時】登場コスト3以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻登場消耗值3以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只登场费用不高于3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "before-timing-header",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, by deleting 1 of your Digimon with the [Unidentified] trait, reduce the play cost by 3.",
                "手札のこのカードを登場させるとき、特徴に「種族不明」を持つ自分のデジモン1体を消滅させることで、支払う登場コスト-3。",
                "使手牌中這張卡片登場時，消滅我方1隻擁有「種族不明」特徵的數碼寶貝，耗費登場消耗值-3。",
                "当将要从手牌中登场此卡牌时，可消灭我方1只拥有“种族不明”特征的数码宝贝，并使需支付的登场费用-3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon had the [Unidentified] trait, you may play 1 [Diaboromon] token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【消滅時】このデジモンが特徴に「種族不明」を持っていたなら、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【消滅時】若此數碼寶貝擁有「種族不明」特徵，使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【消灭时】若此数码宝贝拥有“种族不明”特征，则可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_DISCOUNT_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_low_cost(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_low_cost(ctx),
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
    use crate::cards::card_ex6_diaboromontoken::CARD as TOKEN;

    static UNIDENT_SAC: CardDef = CardDef {
        number: "T-UNID",
        name: "Unidentmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static FOE_C3: CardDef = CardDef {
        number: "T-F3",
        name: "Foethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // Full path: delete a [Unidentified] Digimon to pay the −3 (5 → 2), then the [On Play] deletes a
    // cost-3 opponent Digimon.
    #[test]
    fn discounted_play_then_low_cost_delete() {
        let reg = Registry::new(vec![&CARD, &UNIDENT_SAC, &FOE_C3, &FOE_C5]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-039".into()];
        g.players[0].battle.push(inst(1, &["T-UNID"])); // a [Unidentified] Digimon to sacrifice
        g.players[1].battle.push(inst(10, &["T-F3"])); // cost 3 — deletable
        g.players[1].battle.push(inst(11, &["T-F5"])); // cost 5 — not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the −3
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1])) // sacrifice the [Unidentified] Digimon
                    } else {
                        assert!(options.contains(&10), "cost-3 foe deletable");
                        assert!(!options.contains(&11), "cost-5 foe not a candidate");
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 8, "cost 5 − 3 = 2 paid (10 → 8)");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [Unidentified] Digimon was deleted (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 foe survives"
        );
    }

    // No [Unidentified] Digimon → the discount window never opens (full cost paid).
    #[test]
    fn no_unidentified_digimon_means_no_discount() {
        let reg = Registry::new(vec![&CARD, &FOE_C3]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-039".into()];
        g.players[0].deck = vec!["T-F3".into(); 3];
        g.players[1].deck = vec!["T-F3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-F3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_reduce_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&REDUCE_GATE) {
                saw_reduce_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_reduce_gate,
            "no [Unidentified] Digimon → no discount gate"
        );
        let c = e.committed();
        assert_eq!(c.memory, 5, "full cost 5 paid (10 → 5)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 foe was still deleted"
        );
    }

    // effect[2] `[When Digivolving]`: the same low-cost delete body off the DIGIVOLVE entry (both
    // tests above enter through the `[On Play]` box, effect[1]).
    #[test]
    fn when_digivolving_deletes_low_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &UNIDENT_SAC, &FOE_C3, &FOE_C5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-UNID"])); // the Black Lv.3 digivolve source
        g.players[0].hand = vec!["EX6-039".into()];
        g.players[0].deck = vec!["T-F3".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F3"])); // cost 3 — deletable
        g.players[1].battle.push(inst(11, &["T-F5"])); // cost 5 — not a candidate
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])], // the mandatory "play cost 3 or less" delete pick
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-UNID".to_string(), "EX6-039".to_string()]),
            "Kurisarimon digivolved onto the Black Lv.3"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 foe survives"
        );
        assert_eq!(before - c.memory, 2, "the Black Lv.3 digivolve line cost 2");
    }

    // Inherited [On Deletion]: a deleted Kurisarimon (has [Unidentified]) plays a [Diaboromon] token.
    #[test]
    fn inherited_on_deletion_plays_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &DELETER]);
        let mut g = base();
        // A Kurisarimon top ([Unidentified]) over a buried Kurisarimon supplying the inherited box.
        g.players[0].battle.push(inst(1, &["EX6-039", "EX6-039"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-DiaboromonToken")),
            "the deleted Kurisarimon played a [Diaboromon] token"
        );
    }
}
