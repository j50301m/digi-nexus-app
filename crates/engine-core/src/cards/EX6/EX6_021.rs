//! EX6-021 ArkhaiAngemon（アルケーエンジェモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Principality].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By adding the top or bottom card of your security stack to the hand,
//!     1 of your opponent's Digimon gets -4000 DP for the turn. Then, you may place 1 Digimon card with
//!     the [Angel], [Archangel] or [Three Great Angels] trait from your hand at the bottom of your
//!     security stack.
//!   (Rule) Trait: Has [Angel] type.
//! [Inherited]
//!   [Opponent's Turn] All of your Digimon with the [Angel], [Archangel] or [Three Great Angels] trait
//!     gain ＜Blocker＞.
//! [Security] (none)
//! Q&A: Q3719 — if you have 0 security or you DON'T add the top/bottom security card to hand, you CANNOT
//!   activate the "Then" part. The "by adding …" is a §15-7-2 cost that GATES the whole rest of the
//!   effect (both the -4000 and the "Then" place).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_021::COST_GATE;
use crate::decision::prompt::catalog::ex6_021::END_PICK;
// Mode labels for the top/bottom pick (index 0 = Top, 1 = Bottom — order preserved).
use crate::decision::prompt::catalog::ex6_021::DP_PICK;
use crate::decision::prompt::catalog::ex6_021::MODE_BOTTOM;
use crate::decision::prompt::catalog::ex6_021::MODE_TOP;
use crate::decision::prompt::catalog::ex6_021::PLACE_PICK;

/// A Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait.
fn angel_family_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && matches_angel_family_digimon(d)
}

fn field_angel_family_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_angel_family_digimon(d)
}

fn matches_angel_family_digimon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex6_021::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex6_021::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex6_021::TRAIT_EXACT_3.matches(&d)
}
fn place_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let place_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| angel_family_digimon(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !place_cands.is_empty() {
        let opts: Vec<CardId> = place_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first()
            && let Some(&(index, _)) = place_cands.get(j)
        {
            ops.push(Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index,
                bottom: true,
                face_up: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

/// Apply the DP reduction, then read the hand it produced for the optional placement.
fn debuff_then_place(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return place_from_hand(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: target,
            delta: -4000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _applied| place_from_hand(ctx),
    ))
}

/// `[On Play]`/`[When Digivolving]` shared body.
static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityEndToHand {
        prompt: &END_PICK,
        top_label: &MODE_TOP,
        bottom_label: &MODE_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| debuff_then_place(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "EX6-021",
    name: "アルケーエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PRINCIPALITY],
    rule_traits: &["天使型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By adding the top or bottom card of your security stack to the hand, 1 of your opponent's Digimon gets -4000 DP for the turn. Then, you may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from your hand at the bottom of your security stack.",
            "【登場時】【進化時】自分のセキュリティを上か下から1枚手札に加えることで、ターン終了まで、相手のデジモン1体をDP-4000。その後、自分の手札から、特徴に「天使型」/「大天使型」/「三大天使」を持つデジモンカード1枚を自分のセキュリティの下に置ける。",
            "【登場時】【進化時】從我方安全區上面或下面將1張卡片加入手牌，在回合結束前，對方1隻數碼寶貝的DP值-4000。之後，從我方手牌中，可將1張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡放置在我方安全區下面。",
            "【登场时】【进化时】可将我方安防区最上方或最下方的1张卡牌加入手牌，直到回合结束为止，对方1只数码宝贝的DP-4000。此后，可以从我方的手牌中，将1张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌置于我方安防区最下方。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(field_angel_family_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static ANGEL_HAND: CardDef = CardDef {
        number: "T-AH",
        name: "AngelHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Three Great Angels] recipient for the inherited ＜Blocker＞ grant.
    static TGA_ALLY: CardDef = CardDef {
        number: "T-TGA",
        name: "セラフィモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::THREE_GREAT_ANGELS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: add the security TOP to hand (cost) → opp -4000 → place an [Angel] at the bottom.
    #[test]
    fn on_play_adds_security_debuffs_and_places() {
        let reg = Registry::new(vec![&CARD, &OPP, &ANGEL_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX6-021".into(), "T-AH".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // add the TOP
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // -4000 target
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if e.game().players[0].security.len() == 1 {
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 2000);
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick the [Angel]
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The opponent was debuffed -4000 (6000 → 2000).
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent Digimon got -4000 DP"
        );
        // The [Angel] was placed at the security BOTTOM (index 0), face down.
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(
            bottom.card, "T-AH",
            "the [Angel] was placed at the bottom of security"
        );
        assert!(
            !bottom.faceup,
            "§3-1-3-5: an effect security placement is face down"
        );
        // Security count net unchanged: one removed (added to hand) + one placed = 2.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "one added-to-hand, one placed-in"
        );
    }

    // effect[1] `[When Digivolving]`: the same body off the DIGIVOLVE entry (the tests around it
    // enter through `[On Play]`) — ArkhaiAngemon digivolves onto the Yellow Lv.4 for 3, pays the
    // §15-7-2 "add the security BOTTOM to hand" cost this time, debuffs, and places.
    #[test]
    fn when_digivolving_adds_security_debuffs_and_places() {
        let reg = Registry::new(vec![&CARD, &OPP, &ANGEL_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-AH"])); // the Yellow Lv.4 digivolve source
        g.players[0].hand = vec!["EX6-021".into(), "T-AH".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // for the §8-1-3 digivolve draw
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()), // index 0 = the BOTTOM — the one added to hand
            SecCard::down("T-AH".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Number(1)))), // add the security BOTTOM (0 = Top, 1 = Bottom)
                Answer::Iids(vec![10]),                              // the -4000 DP target
                Answer::Bool(true),       // accept the "you may place" gate
                Answer::Indices(vec![0]), // the [Angel] card in hand
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent Digimon got -4000 DP"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the security BOTTOM card was added to hand (the §15-7-2 cost)"
        );
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert_eq!(
            bottom.card, "T-AH",
            "the [Angel] was placed at the bottom of security"
        );
        assert!(
            !bottom.faceup,
            "§3-1-3-5: an effect security placement is face down"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "one added-to-hand, one placed-in"
        );
    }

    // Q3719 REVERT-PROOF: with 0 security, the WHOLE effect (incl. -4000) does nothing.
    #[test]
    fn no_security_means_no_effect() {
        let reg = Registry::new(vec![&CARD, &OPP, &ANGEL_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX6-021".into(), "T-AH".into()];
        // no security
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000,
            "Q3719: no security card to add → the -4000 (and the place) never happen"
        );
    }

    // §15-1-6 / Q749: the place pool is the hand the paid cost PRODUCED. Empty hand, an [Angel] on
    // top of security → the card the cost adds is itself the one placed back at the bottom.
    #[test]
    fn the_place_pool_is_the_hand_the_cost_produced() {
        let reg = Registry::new(vec![&CARD, &OPP, &ANGEL_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX6-021".into()]; // nothing else — the hand empties on play
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()), // index 0 = bottom
            SecCard::down("T-AH".into()),   // index 1 = TOP, the [Angel]
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Number(0)))), // add the security TOP (the [Angel])
                Answer::Iids(vec![10]),                              // the -4000 DP target
                Answer::Bool(true),       // accept the "you may place" gate
                Answer::Indices(vec![0]), // the [Angel] the cost just added
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-AH"),
            "the added [Angel] goes back at the bottom of security"
        );
        assert_eq!(c.players[0].security.len(), 2, "one out, one back in");
        assert!(
            c.players[0].hand.is_empty(),
            "the added card left the hand again"
        );
    }

    // §15-7-4: the "by adding …" is optional processing — declining it ends the whole effect.
    #[test]
    fn declining_the_cost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &ANGEL_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX6-021".into(), "T-AH".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)], // decline the cost
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000,
            "no cost paid ⇒ no -4000"
        );
        assert_eq!(c.players[0].security.len(), 2, "security untouched");
    }

    // Inherited [Opponent's Turn]: all your Angel-family Digimon gain ＜Blocker＞ on the opponent's turn.
    #[test]
    fn inherited_blocker_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TGA_ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 20;
        // ArkhaiAngemon buried under a plain Lv.4 host so its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX6-021", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-TGA"])); // a [Three Great Angels] ally
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "the [Three Great Angels] ally gains ＜Blocker＞ on the opponent's turn"
        );
    }

    // Inherited grant is [Opponent's Turn] only: on YOUR turn it is inactive.
    #[test]
    fn inherited_blocker_inactive_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TGA_ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX6-021", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-TGA"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[Opponent's Turn] grant is inactive on your turn"
        );
    }
}
