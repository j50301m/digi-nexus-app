//! BT7-019 Strabimon（ストラビモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, [Beastkin], Variable.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Hybrid] in its traits,
//!         [Susanoomon], or [Koji Minamoto] among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//! Inherited: [On Deletion] You may play 1 [Koji Minamoto] from your hand without paying its memory
//!            cost.
//! Security: (none)
//!
//! - effect[0] `[On Play]` reveal-top-4 → add 1 with [Hybrid] trait OR name [Susanoomon] OR name
//!   [Koji Minamoto], rest to deck BOTTOM. The OR (trait OR two names) has no single `CardFilter`, so
//!   the matching offsets are built by hand and a mandatory-if-any pick (forced when exactly one)
//!   chooses which to add; the owned reveal batch routes the chosen card to hand and
//!   the rest to the deck bottom (the default route).

use crate::card_query::catalog::bt7_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_019::ADD_PICK;
use crate::decision::prompt::catalog::bt7_019::KOJI_PLAY_GATE;

/// "a card with [Hybrid] in its traits, [Susanoomon], or [Koji Minamoto]" — the reveal-add OR
/// predicate. The trait is read via the §A7 rule-trait view (a LITERAL "Hybrid" trait string — this
/// card itself is NOT a Hybrid form, so `is_hybrid` is intentionally NOT used); the names are
/// alias-aware.
fn add_target(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_1)
        || r.matches_name(&query::NAME_EXACT_SUSANOOMON)
        || r.matches_name(&query::PRINTED_1)
}

/// "[Koji Minamoto]" (name-exact, alias-aware) — the inherited [On Deletion] play target.
fn koji(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    // Mandatory-if-any pick (forced when exactly one matches); shared reveal-add pick helper.
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, add_target, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn on_deletion_play_koji(ctx: &ActivationCtx) -> RunResult {
    // Inherited `[On Deletion]`: "you may play 1 [Koji Minamoto] from your hand without paying its
    // cost" — labeled gate first, then the mandatory pick (skip the whole clause if no Koji in hand).
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| (koji)(&card), &KOJI_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-019",
    name: "ストラビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Koji Minamoto] from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、「源輝二」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張「源輝二」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张“源辉二”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Hybrid] in its traits, [Susanoomon], or [Koji Minamoto] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「ハイブリッド体」を持つカードか「スサノオモン」か「源輝二」1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「混合體」特徵的卡片或「須佐之男獸」或「源輝二」加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“混合体”特征的卡牌或“须佐之男兽”或“源辉二”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal_add(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_koji(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_CARD: CardDef = CardDef {
        number: "T-HYB",
        name: "ヴォルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::WARRIOR],
        ..CardDef::EMPTY
    };
    static KOJI_TAMER: CardDef = CardDef {
        number: "T-KOJI",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big attacker on the opponent's side that wins the battle, deleting a host carrying Strabimon
    // as a digivolution card → fires Strabimon's inherited [On Deletion].
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal top 4 (one [Hybrid] card among them), add it to hand, rest to deck bottom.
    #[test]
    fn on_play_adds_hybrid_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &HYBRID_CARD, &PLAIN, &KOJI_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // Deck top→down: HYBRID_CARD (offset 0), then 3 PLAINs. (tail = top.)
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-HYB".into(),
        ];
        g.players[0].hand = vec!["BT7-019".into()];
        let mut e = Engine::new(g, &reg);
        // play Strabimon — one revealed card matches; the engine still presents the 1-of-1 add pick
        // (a forced single pick is still shown/confirmed).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HYB".to_string()),
            "the [Hybrid] card was added to hand"
        );
        // The other 3 went to the deck bottom; deck size = 4 − 1 added = 3.
        assert_eq!(c.players[0].deck.len(), 3, "rest placed at deck bottom");
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-HYB".to_string()),
            "the added card left the deck"
        );
    }

    // [On Play] with no matching card among the top 4: nothing added, all 4 routed to deck bottom.
    #[test]
    fn on_play_no_match_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        g.players[0].hand = vec!["BT7-019".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "nothing matched → nothing added"
        );
        assert_eq!(c.players[0].deck.len(), 4, "all 4 remain in the deck");
    }

    // Inherited [On Deletion]: when a host carrying Strabimon as a digivolution card is deleted in
    // battle, Strabimon's inherited box offers to play a [Koji Minamoto] from hand for free.
    #[test]
    fn inherited_on_deletion_plays_koji_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &KOJI_TAMER, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        // iid 1: a host (PLAIN top, 3000 DP, suspended → attackable) with Strabimon as a digivolution
        // card under it. The opponent's 13000-DP attacker deletes it in battle.
        let mut host = inst(1, &["BT7-019", "T-PLAIN"]);
        host.suspended = true;
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["T-KOJI".into()];
        g.players[1].battle.push(inst(20, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the inherited [On Deletion] gate"
        );
        let r = e.answer_choice(Answer::Indices(vec![0])); // opt in to play Koji
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Indices(vec![0])) // the only [Koji Minamoto] in hand
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host lost the battle and was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KOJI")),
            "the [Koji Minamoto] Tamer was played from hand for free"
        );
    }
}
