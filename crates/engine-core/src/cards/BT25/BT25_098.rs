//! BT25-098 Cyber Engage（サイバーエンゲージ） — Option / Yellow / use cost 3 / [Appmon].
//! [Effect]
//!   ＜Use Req. ([Appmon] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Main] Reveal the top 3 cards of your deck. Add 1 [Appmon] trait card among them to the hand.
//!     Trash the rest. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!   ・You may play 1 [Appmon] trait card from your hand with the cost reduced by 3.
//! [Security] [Security] Place this card in the battle area.
//! ja: ≪使用条件《特徴「アプモン」》≫（指定のカードで色条件を無視できる）【メイン】自分のデッキの
//!   上から3枚オープンする。その中の特徴「アプモン」を持つカード1枚を手札に加える。残りは破棄する。
//!   その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・自分の手札から、特徴「アプモン」
//!   を持つカード1枚を支払うコスト-3で登場できる。
//!   【セキュリティ】このカードをバトルエリアに置く。
//! Q&A: Q6464.

use crate::card_query::catalog::bt25_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_098::DELAY_GATE;
use crate::decision::prompt::catalog::bt25_098::DELAY_PLAY_PICK;

/// A card with the [Appmon] trait (any card type — both the reveal-add filter and the ＜Delay＞
/// play target).
fn appmon_trait_card(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    appmon_trait_card(card)
}

/// On-use `[Main]`: reveal 3 / add 1 [Appmon]-trait card / trash the rest, then place this card
/// in the battle area.
fn main_reveal_then_place(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest_then(ctx, 3, appmon_trait_card, |_| {
        Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
    })
}

/// In-battle ＜Delay＞ payload: trash this Option (the §16-17 activation cost), then the gated
/// optional discounted hand play.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // On USE this box runs with self_iid == None — self-guard to a no-op (ST12-15 shape).
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: "by trashing this card in your battle area" is optional — the gate is the run's
        // first question. The play inside the continuation is the card's own separate "you may".

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            let p = ctx.controller;
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| appmon_trait_card(&d)))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            // "You may play 1 [Appmon] trait card…" — a labeled gate, then the mandatory pick. Declining
            // (or an empty hand) still pays the Delay trash above (§16-17: the trash is the activation
            // cost, not part of the optional play).
            if !cands.is_empty() {
                let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
                if let Some((index, _)) = ctx
                    .for_play(
                        p,
                        CardZone::Hand,
                        ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PLAY_PICK),
                    )?
                    .first()
                    .and_then(|&j| cands.get(j).cloned())
                {
                    ops.push(Op::PlayCardFromZone {
                        payment: Payment::PrintedCost { discount: 3 },
                        player: p,
                        zone: Zone::Hand,
                        index,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    });
                }
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[Security]`: place this card in the battle area (not a "use").
fn security_place(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-098",
    name: "サイバーエンゲージ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::APPMON],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 [Appmon] trait card among them to the hand. Trash the rest. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴「アプモン」を持つカード1枚を手札に加える。残りは破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」特徵的卡片加入手牌。廢除其餘卡片。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”特征的卡牌加入手牌。剩余的卡牌丢弃。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・You may play 1 [Appmon] trait card from your hand with the cost reduced by 3.",
                "【メイン】≪ディレイ≫・自分の手札から、特徴「アプモン」を持つカード1枚を支払うコスト-3で登場できる。",
                "【主要】《延遲》・從我方手牌中，1張擁有「APP獸」特徵的卡片耗費登場消耗值-3即可登場。",
                "【主要】《延迟》\n·可以从我方的手牌中，以需支付的费用-3登场1张拥有“应用兽”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): reveal-add + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_then_place(ctx),
        }),
        // In-battle <Delay> [Main] (Top): trash this + the discounted optional play.
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        // [Security]: place in battle.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP4: CardDef = CardDef {
        number: "T-APP4",
        name: "Appfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static APP3: CardDef = CardDef {
        number: "T-APP3",
        name: "Appthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] on use: reveal 3, add the [Appmon] card, trash the rest, and the card itself lands
    // in the battle area (waived colour via the on-field [Appmon]).
    #[test]
    fn use_reveals_adds_appmon_and_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &APP3, &APP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-APP3"])); // [Appmon] → the use-req waiver (yellow §4-22 too)
        g.players[0].hand = vec!["BT25-098".into()];
        // top 3 (tail = top): APP4(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-APP4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // add the [Appmon]
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP4"),
            "the [Appmon] card was added"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "rest trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-098")),
            "this card was placed in the battle area (§16-17)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT25-098"),
            "not trashed"
        );
        assert_eq!(c.memory, 5 - 3, "use cost 3 paid");
    }

    // <Delay>: not activatable the turn it entered; on a later turn the activation trashes the
    // card and plays the [Appmon] hand card at −3. Declining the play still trashes the card.
    #[test]
    fn delay_plays_discounted_appmon_and_trashes_self() {
        let reg = Registry::new(vec![&CARD, &APP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        let mut placed = inst(1, &["BT25-098"]).with_effect_placement();
        placed.entered_turn = 3; // placed THIS turn → §16-17 lockout
        g.players[0].battle.push(placed);
        g.players[0].hand = vec!["T-APP4".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "＜Delay＞ can't activate the turn it was placed (§16-17)"
        );
        // A later turn: the lockout is open.
        g.players[0].battle[0].entered_turn = 2;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // ＜Delay＞ gate
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // play gate
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // T-APP4
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT25-098"),
            "the Delay card was trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-APP4")),
            "the [Appmon] was played"
        );
        assert_eq!(
            c.memory,
            5 - 1,
            "play cost 4 − 3 = 1 paid (Q6464: only THIS activation's −3)"
        );
    }

    // <Delay> declined play: the activation cost (the trash) is still paid.
    #[test]
    fn delay_decline_still_trashes_self() {
        let reg = Registry::new(vec![&CARD, &APP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        let mut placed = inst(1, &["BT25-098"]).with_effect_placement();
        placed.entered_turn = 2;
        g.players[0].battle.push(placed);
        g.players[0].hand = vec!["T-APP4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // ＜Delay＞ gate
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle); // decline the play
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT25-098"),
            "trashed even on decline"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP4"),
            "the hand card stayed"
        );
        assert_eq!(c.memory, 5, "no play → no cost");
    }

    // [Security]: the revealed card places itself in the battle area (not trashed).
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].security = vec![SecCard::down(("BT25-098".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-098")),
            "the [Security] box placed the card in the DEFENDER's battle area"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "BT25-098"),
            "not trashed"
        );
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing — the activation never happened.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &APP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        let mut placed = inst(1, &["BT25-098"]).with_effect_placement();
        placed.entered_turn = 2;
        g.players[0].battle.push(placed);
        g.players[0].hand = vec!["T-APP4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Delay card is still in the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP4"),
            "the hand card stayed"
        );
        assert_eq!(c.memory, 5, "nothing was paid");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ is still declarable"
        );
    }
}
