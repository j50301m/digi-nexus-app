//! BT17-060 Armageddemon（アーマゲモン） — Digimon / Black·White / Lv.7 / DP 15000 / play 16 / Mega / Unknown /
//!   [Unidentified].
//! Digivolve: Black·White Lv.6: Cost 7.
//! [Effect] When this card would be played from the hand, by placing up to 13 cards with the
//!     [Unidentified] trait or [Diaboromon] in their texts from your trash at the bottom of the deck,
//!     reduce the play cost by 1 for each one.
//!   ＜Rush＞ ＜Blocker＞ ＜Reboot＞
//!   [On Play] [When Digivolving] Delete up to 15 play cost's total worth of your opponent's Digimon.
//!   [Your Turn] This Digimon can also attack your opponent's unsuspended Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q4906.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_060::DELETE_SUM;
use crate::decision::prompt::catalog::bt17_060::RETURN_MASS;

/// A trash card eligible for the WouldBePlayed cost: the [Unidentified] trait OR [Diaboromon] in its
/// text (Q4906). The two overlap; the union is the contract.
fn armageddemon_trash_material(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt17_060::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt17_060::TEXT_DIABOROMON.matches(&d)
}

static WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: false,
        accept: armageddemon_trash_material,
        count: CostCardCount::UpTo(13),
        position: CostPlacementPosition::Bottom,
        prompt: &RETURN_MASS,
        auto_all: false,
    }),
    benefit: &EffectStage::Replace(|_, input| {
        Replace::ReducePlayCost(
            input
                .paid()
                .map_or(0, |paid| paid.applied().count(0) as i32),
        )
    }),
});

fn delete_sum(ctx: &Ctx) -> RunResult {
    let picked =
        ctx.pick_sum_capped_play_cost_prompt(Filter::opponent_digimon(), 15, &DELETE_SUM)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: picked }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-060",
    name: "アーマゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(16),
    // Printed "Black/White Lv.6" = OR (§4-24) → two single-colour lines (a one-line
    // `&[Black, White]` ANDs them, wrongly demanding a source that is BOTH colours).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::White],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    properties: &[Property::Rush, Property::Blocker, Property::Reboot],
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
                "[On Play] [When Digivolving] Delete up to 15 play cost's total worth of your opponent's Digimon.",
                "【登場時】【進化時】登場コスト合計15まで、相手のデジモンを消滅させる。",
                "【登場時】【進化時】消滅對方合計在登場消耗值15以內的數碼寶貝。",
                "【登场时】【进化时】消灭对方登场费用合计最多为15的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, by placing up to 13 cards with the [Unidentified] trait or [Diaboromon] in their texts from your trash at the bottom of the deck, reduce the play cost by 1 for each one.",
                "手札のこのカードを登場させるとき、自分のトラッシュの特徴に「種族不明」を持つか「ディアボロモン」の記述があるカード13枚までをデッキの下に置くことで、置いた1枚ごとに、支払う登場コスト-1。",
                "使手牌中這張卡片登場時，將至多13張我方廢卡區中擁有「種族不明」特徵或有記載「超惡魔獸」的卡片放置在卡組下面，每放置1張，耗費登場消耗值-1。",
                "当将要从手牌中登场此卡牌时，可将我方废弃区中最多13张拥有“种族不明”特征或记述有“超恶魔兽”的卡牌置于卡组最下方，每放置1张，需支付的登场费用-1。",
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
                stages: &WOULD_BE_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_sum(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_sum(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "X/Y" digivolve = OR (§4-24): every printed colour line is single-colour so a
        // mono-colour source qualifies. A one-line `&[X, Y]` ANDs them (reverting this split fails).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    static DIABO_TRASH: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static SRC6: CardDef = CardDef {
        number: "T-S6",
        name: "Src6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP_CHEAP: CardDef = CardDef {
        number: "T-OPPC",
        name: "OppCheap",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] / [When Digivolving]: delete up to 15 play-cost worth of opponent Digimon.
    #[test]
    fn on_play_deletes_up_to_15_play_cost() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 16;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT17-060".into()];
        // Two cost-5 opponent Digimon (10 total ≤ 15 → both deletable).
        g.players[1].battle.push(inst(10, &["T-OPPC"]));
        g.players[1].battle.push(inst(11, &["T-OPPC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The sum-capped delete is answered with iids (both cost-5 opponent Digimon).
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both cost-5 opponent Digimon were deleted (10 ≤ 15 play-cost cap)"
        );
    }

    // box2 [When Digivolving] (same body as box1 [On Play], but via a real digivolve): delete up to
    // 15 play-cost worth of opponent Digimon.
    #[test]
    fn when_digivolving_deletes_up_to_15_play_cost() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 16;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S6"])); // Black·White Lv.6 source
        g.players[0].hand = vec!["BT17-060".into()];
        g.players[0].deck = vec!["T-S6".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPPC"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-5 opponent Digimon was deleted"
        );
    }

    // WouldBePlayed: placing 2 [Unidentified] trash cards reduces the play cost by 2.
    #[test]
    fn would_be_played_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &DIABO_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 20; // plenty to afford even without the reduction
        g.next_iid = 50;
        g.players[0].hand = vec!["BT17-060".into()];
        g.players[0].trash = vec!["T-DIA".into(), "T-DIA".into()];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The WouldBePlayed mass-pick: place both [Unidentified] trash cards (−2 cost).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                // No opponent Digimon → the sum-capped delete (if it pauses) takes nothing.
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The two trash cards went to the deck bottom (the §15-7 cost), and Armageddemon is on field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-060")),
            "Armageddemon was played"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the 2 trash cards left the trash (to deck bottom)"
        );
        // Cost 16 − 2 = 14 spent → memory dropped by 14, not 16.
        assert_eq!(
            c.memory,
            mem_before - 14,
            "play cost reduced by 2 (placed 2 cards)"
        );
    }
}
