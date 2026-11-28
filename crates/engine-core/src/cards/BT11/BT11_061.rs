//! BT11-061 Vemmon（ベムモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, Unknown type, Unknown attr.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (Rule) You can include up to 50 copies of cards with this card's card number in your deck.
//!         [Main] By suspending this Digimon, reveal the top 3 cards of your deck. Add up to 1
//!           [Snatchmon], [Destromon], [Galacticmon], or [Fusionize] among them to your hand, and
//!           place 1 [Vemmon] among them under this Digimon as its bottom digivolution card. Place the
//!           rest at the bottom of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When this Digimon would digivolve into [Destromon] or
//!           [Galacticmon], reduce the digivolution cost by 1.
//! Security: (none)
//!
//! References: Q2093, Q2094, §1-4-1-2, §15-7, §2-3-1-2, §2-3-4-6.

use crate::card_query::catalog::bt11_061 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_061::GROUP_NAMED_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_061::GROUP_VEMMON_UNDER;

use crate::decision::prompt::catalog::bt11_061::MAIN_GATE;
use crate::decision::prompt::catalog::bt11_061::NAME_PICK;
use crate::decision::prompt::catalog::bt11_061::VEMMON_PICK;

/// "[Snatchmon], [Destromon], [Galacticmon], or [Fusionize] in its name" (exact name (§2-3-1-2), alias-aware).
fn named_add(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_SNATCHMON)
        || d.matches_name(&query::PRINTED_1)
        || d.matches_name(&query::PRINTED_2)
        || d.matches_name(&query::NAME_EXACT_2)
}

/// "into [Destromon] or [Galacticmon]" — the inherited digivolve-cost-reduction target predicate.
fn into_destromon_galacticmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2)
}

/// Inherited `[Your Turn]` `When::WouldDigivolve` cost reducer: while this Vemmon is a digivolution
/// card under the CARRIER, a digivolve of the carrier INTO a [Destromon]/[Galacticmon]-name target
/// costs 1 less. Authored as a `Replace::ReduceDigivolveCost` reducer (NOT a declarative
/// `digivolve_cost_mods` entry — those are only read off the source's TOP card, never an inherited
/// under-card; the BT11-064 idiom). `[Once Per Turn]` is the box quota; the reducer fires once per
/// digivolve.
fn inherited_would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // The inherited box fires for the CARRIER instance it sits under (`ctx.self_iid` = carrier);
    // it must be the one digivolving.
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    let Some(into_def) = ctx.registry.get(into) else {
        return Ok(Outcome::Nothing);
    };
    if !into_destromon_galacticmon(&into_def) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

const MAIN_REVEAL_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Digimon" cost is unpayable if already suspended or
        // suspend-restricted → the whole [Main] does nothing.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-4: "by suspending this Digimon" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::reveal(
                ctx.controller,
                3,
                RevealRemainder::DeckBottom,
                move |ctx, batch| route_revealed(ctx, batch, me),
            ))
        }),
    }),
};

fn route_revealed(ctx: &Ctx, batch: RevealBatch, me: Iid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
        revealed_offsets_where(&reveal, pred)
    };
    // ONE window: the optional "up to 1 [named]" add and the mandatory "place 1
    // [Vemmon]" (Q2093) are roles over the same reveal — "a card can't be both added AND placed"
    // is the window's unconditional cross-role exclusion.
    let name_offsets = offsets_where(&named_add);
    let vemmon_offsets = offsets_where(&|d| d.matches_name(&query::NAME_EXACT_VEMMON));
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: NAME_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_NAMED_ADD.clone()),
                    eligible: name_offsets,
                    min: 0,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: VEMMON_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_VEMMON_UNDER.clone()),
                    eligible: vemmon_offsets,
                    min: 1, // "place 1" — mandatory when a [Vemmon] was revealed
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let name_chosen: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    let vemmon_chosen: Vec<DeckOffset> = sets.get(1).cloned().unwrap_or_default();

    let mut ops = Vec::new();
    if !name_chosen.is_empty() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: name_chosen,
        });
    }
    if !vemmon_chosen.is_empty() {
        ops.push(Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vemmon_chosen,
            host: me,
            below_top: false,
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-061",
    name: "ベムモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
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
                "[Main] By suspending this Digimon, reveal the top 3 cards of your deck. Add up to 1 [Snatchmon], [Destromon], [Galacticmon], or [Fusionize] among them to your hand, and place 1 [Vemmon] among them under this Digimon as its bottom digivolution card. Place the rest at the bottom of your deck in any order.",
                "【メイン】このデジモンをレストさせることで、自分のデッキの上から3枚オープンする。その中の「スナッチモン」か「デストロモン」か「ラグナモン」か「フュージョナイズ」1枚を手札に加え、「ベムモン」1枚をこのデジモンの進化元の下に置く。残りは好きな順番でデッキの下に戻す。",
                "【主要】使此數碼寶貝休息，從我方卡組最上面翻開3張卡片。將其中1張「掠奪獸」或「殲滅獸」或「末日浩劫獸」或「化敵為己」加入手牌，1張「異眼獸」放置在此數碼寶貝的進化元下面。其餘卡片依任意順序放回卡組下面。",
                "【主要】可将此数码宝贝转换为休息状态，并翻开我方卡组最上方的3张卡牌。将其中的1张“抢夺兽”或“歼灭兽”或“诸神黄昏兽”或“合体吸收”加入手牌，1张“贝姆兽”置于此数码宝贝的进化源最下方。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve into [Destromon] or [Galacticmon], reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが「デストロモン」か「ラグナモン」に進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化成「殲滅獸」或「末日浩劫獸」時，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化成“歼灭兽”或“诸神黄昏兽”时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_REVEAL_STAGES,
            },
        ),
        // Inherited [Your Turn][Once Per Turn] digivolve-cost reducer (see fn comment): authored as a
        // `When::WouldDigivolve` reducer because the declarative `digivolve_cost_mods` path only reads
        // the source's TOP card, never an inherited under-card.
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_reduce(ctx),
            },
        ),
    ],
    // (Rule) "up to 50 copies of cards with this card's card number in your deck" — §2-3-4-6
    // (the deck-building copy limit BECOMES 50), escaping the §1-4-1-2 default of 4.
    deck_copy_limit: Some(50),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SNATCH: CardDef = CardDef {
        number: "T-SN",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Destromon] hand target (Lv.4, printed cost 6) for the inherited cost-cut test.
    static DESTRO: CardDef = CardDef {
        number: "T-DES",
        name: "デストロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Main]: suspend self, reveal 3 (Snatchmon, Vemmon, Fill), add Snatchmon to hand, place Vemmon
    // under self as the bottom dv-card, rest to deck bottom.
    #[test]
    fn main_adds_named_places_vemmon_under() {
        let reg = Registry::new(vec![&CARD, &SNATCH, &VEM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-061"], false)); // Vemmon, unsuspended
        // revealed top 3 (tail = top): Snatchmon(o0), Vemmon(o1), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-VEM".into(), "T-SN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "roles select cards from an actual public batch"
                    );
                    assert!(
                        e.game().players[0].battle[0].suspended,
                        "the cost already resolved"
                    );
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Hand, cards, .. }
                    if cards.iter().flatten().any(|card| card == "T-VEM")
            )),
            "the under-role card never passes through hand"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "self suspended (cost)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SN".to_string()),
            "Snatchmon added to hand"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_bottom(),
            Some(&"T-VEM".to_string()),
            "Vemmon placed under self as bottom dv-card"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "the rest went to deck bottom"
        );
    }

    // Inherited [Your Turn] cost cut: digivolving a Vemmon-carrying source INTO [Destromon] costs 1
    // less (6 → 5).
    #[test]
    fn inherited_cost_cut_into_destromon() {
        let reg = Registry::new(vec![&CARD, &VEM, &DESTRO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // A Lv.3 black source with Vemmon as a digivolution card under it (the inherited mod is live).
        g.players[0]
            .battle
            .push(inst(1, &["BT11-061", "T-VEM"], false));
        g.players[0].hand = vec!["T-DES".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            5,
            "Destromon line cost 6 − 1 = 5 (10 → 5)"
        );
    }

    // [Main]: already suspended → the "by suspending this Digimon" cost is unpayable → nothing.
    #[test]
    fn main_unpayable_when_suspended() {
        let reg = Registry::new(vec![&CARD, &VEM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-061"], true)); // already suspended
        g.players[0].deck = vec!["T-VEM".into(), "T-VEM".into(), "T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        // [Main] is not even legal when the cost is unpayable; if driven it no-ops.
        let legal = crate::legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 }));
        // The card's run fail-closes; whether legal or not, no reveal happens.
        if legal {
            let r = e.act(Action::ActivateMain { iid: 1 });
            assert_eq!(r, StepResult::Idle);
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "no reveal (cost unpayable)");
    }

    #[test]
    fn rule_50_copies_is_zero_code() {
        // The (Rule) "up to 50 copies" is a deckbuilding rule with no CardDef field — nothing to assert
        // beyond the card being a plain Lv.3 (the rule is enforced at deck construction, not in-engine).
        assert_eq!(CARD.level, 3);
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &SNATCH, &VEM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT11-061"], false)));
        g.players[0].deck = vec!["T-FILL".into(), "T-VEM".into(), "T-SN".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Vemmon cannot declare the [Main]: {legal:?}"
        );
    }

    // §15-7-4: declining the gate suspends nothing and reveals nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SNATCH, &VEM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-061"], false));
        g.players[0].deck = vec!["T-FILL".into(), "T-VEM".into(), "T-SN".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "not suspended — the cost was never paid"
        );
        assert!(c.players[0].hand.is_empty(), "nothing added to hand");
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
