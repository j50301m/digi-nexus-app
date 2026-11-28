//! BT10-086 Omnimon (X Antibody)（オメガモンX抗体） — White Digimon, Lv.7, DP 16000, play cost 16, Mega,
//! Vaccine, [Holy Warrior]/[Royal Knight]/[X-Antibody].
//! Digivolve: from a Red OR a Blue Lv.6 for cost 7 (two single-colour OR lines).
//! Special Digivolution Condition: [Digivolve] 3 from [Omnimon].
//! Effect:
//!   When a Digimon with [X Antibody] in its digivolution cards would digivolve into this card, reduce
//!     the digivolution cost by 2.
//!   [When Digivolving] Return all of your opponent's Digimon with the highest level to the bottom of
//!     their owners' decks in any order.
//!   [When Digivolving][When Attacking][Once Per Turn] By placing 1 [X Antibody] or level 6 card from
//!     this Digimon's digivolution cards at the bottom of its owner's deck, reveal all of your
//!     opponent's security cards, and trash 1 of them. Place the rest in your opponent's security
//!     stack face down. Then, your opponent shuffles their security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! Both bare-bracket "[X Antibody]" references below are §2-3-1-2 NAME references — the card NAMED
//! "X Antibody" (BT9-109, and EX5-070 via its "(Rule) Name: Also treated as [X Antibody]" alias),
//! NOT the "X-Antibody" TRAIT this card itself carries. The JA face writes 進化元に「X抗体」がある /
//! 進化元の「X抗体」, the Q1899/Q1902/Q1834 idiom shared with BT9-095/BT9-097/BT11-107; when a box
//! means the trait it spells it out ("in its traits" / 特徴に), as BT9-109's own [When Attacking]
//! box does.
//!
//! Q2009: the activating player chooses the revealed card to trash.
//! Q2010: trashing a revealed card triggers security removal, not trashing from security.

use crate::card_query::catalog::bt10_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_086::SEC_COST_GATE;
use crate::decision::prompt::catalog::bt10_086::SEC_COST_PICK;

/// A digivolution under-card eligible for the M6 cost: 進化元の「X抗体」かLv.6のカード — a card NAMED
/// "X Antibody" OR a level-6 card (the name and the level are two independent alternatives).
fn x_antibody_or_lv6(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || d.printed_level().equal_to(6)
}

/// Whether the field instance `iid` has a card NAMED "X Antibody" among its digivolution cards.
fn has_x_antibody_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    })
}

fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !ctx
        .digivolving_digimon_sources()
        .iter()
        .any(|source| has_x_antibody_under(ctx, source.clone()))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

fn when_digivolving_return_highest(ctx: &Ctx) -> RunResult {
    // "Return all of your opponent's Digimon with the highest level to the bottom of their owners'
    // decks." Compute the max printed level among the opponent's Digimon.
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(opp.iter().map(|i| {
        top_card_def(ctx.game, ctx.registry, i).map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));

    if !max.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    let targets = ctx.all_digimons(Filter::opponent_digimon().min_level(max));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToDeck {
            targets,
            top: false,
        }
        .into_ops(),
    ))
}

static REVEAL_SECURITY_COST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SEC_COST_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| x_antibody_or_lv6(d),
        prompt: &SEC_COST_PICK,
        to_deck_bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::RevealAllSecurityChoose {
            player: 1 - ctx.controller,
            destination: RevealedSecurityDestination::Trash,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT10-086",
    name: "オメガモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        // two single-colour OR lines from Lv.6 for cost 7.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        // Special Digivolution Condition: [Digivolve] 3 from [Omnimon] (bare-name, no colour).
        DigivolveReq {
            cost: 3,
            name_exact: Some("オメガモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return all of your opponent's Digimon with the highest level to the bottom of their owners' decks in any order.",
                "【進化時】最もLv.の高い相手のデジモン全てを好きな順番でデッキの下に戻す。",
                "【進化時】將對方全數Lv.最高的數碼寶貝依任意順序放回卡組下面。",
                "【进化时】将对方所有Lv.最高的数码宝贝自选顺序放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn] By placing 1 [X Antibody] or level 6 card from this Digimon's digivolution cards at the bottom of its owner's deck, reveal all of your opponent's security cards, and trash 1 of them. Place the rest in your opponent's security stack face down. Then, your opponent shuffles their security stack.",
                "【進化時】【アタック時】[ターンに1回]このデジモンの進化元の「X抗体」かLv.6のカード1枚をデッキの下に戻すことで、相手のセキュリティを全てオープンし、その中の1枚を破棄する。残りは相手のセキュリティに裏向きで置く。その後、相手は相手のセキュリティをシャッフルする。",
                "【進化時】【攻擊時】［每回合1次］將1張此數碼寶貝的進化元的「X抗體」或Lv.6的卡片放回卡組下面，並翻開對方安全區全數卡片，廢棄其中1張。其餘卡片背面朝上放置在對方安全區。之後，對方將對方的安全區卡片洗牌。",
                "【进化时】【攻击时】[每回合1次]可将此数码宝贝进化源中的1张“X抗体”或Lv.6的卡牌放回到卡组最下方，并翻开对方的所有安防卡牌，丢弃其中1张。剩余的卡牌正面朝下置于对方的安防区。此后，对方切洗其安防卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When a Digimon with [X Antibody] in its digivolution cards would digivolve into this card, reduce the digivolution cost by 2.",
                "進化元に「X抗体」があるデジモンがこのカードに進化するとき、支払う進化コスト-2。",
                "將進化元中有「X抗體」的數碼寶貝進化為這張卡片時，耗費進化消耗值-2。",
                "当进化源中存在“X抗体”的数码宝贝将要进化成此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_return_highest(ctx),
            },
        ),
        // [When Digivolving][When Attacking][Once Per Turn] — one combined When → one shared OPT.
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &REVEAL_SECURITY_COST_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static XA_UNDER: CardDef = CardDef {
        number: "T-XAU",
        name: "XAUnder",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    /// The card NAMED "X Antibody" (BT9-109's shape): NO [X-Antibody] trait and NOT level 6, so
    /// only the NAME can satisfy either "[X Antibody]" reference.
    static XA_NAMED: CardDef = CardDef {
        number: "T-XAN",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    /// Its mirror: the [X-Antibody] TRAIT with a different name, and NOT level 6 (T-XAU is Lv.6 and
    /// would pass the M6 cost on the level alone) — so only the trait could satisfy a reference.
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XAT",
        name: "XTraitmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    /// A Lv.5 [Omnimon] — enters via the "[Digivolve] 3 from [Omnimon]" special line, so it does not
    /// leave a level-6 card in the digivolution cards to pay the M6 cost with.
    static OMNI5: CardDef = CardDef {
        number: "T-OM5",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static SECF: CardDef = CardDef {
        number: "T-SECF",
        name: "Secfmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [When Digivolving]: return all highest-level opp Digimon to deck bottom (driven via a direct
    // effect-box run isn't reachable in isolation, so build the board and run the box through the
    // standard digivolve path would need a Lv.6 source; here test the pure run via ActivateMain
    // would be wrong — instead test the highest-level computation by digivolving from a Lv.6 source.)
    #[test]
    fn when_digivolving_returns_highest_level() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6, &XA_UNDER]);
        let mut g = game();
        // p0 source = a Red Lv.6 with an X-Antibody under-card (so the cost reduce + line match).
        g.players[0].battle.push(stack_of(1, &["T-XAU", "T-OPP6"])); // top OPP6 (Red Lv.6) over XA under
        g.players[0].hand = vec!["BT10-086".into()];
        g.players[0].deck = vec!["T-OPP5".into(); 5];
        // opponent: a Lv.6 (highest) + a Lv.5 → only the Lv.6 returns.
        g.players[1].battle.push(stack_of(10, &["T-OPP6"]));
        g.players[1].battle.push(stack_of(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the M6 box
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 opp returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 opp stays"
        );
    }

    // "a Digimon with [X Antibody] in its digivolution cards" is a §2-3-1-2 NAME reference: an
    // under-card NAMED "X Antibody" reduces the cost by 2 …
    #[test]
    fn x_antibody_source_reduces_digivolve_cost_by_2() {
        let reg = Registry::new(vec![&CARD, &OPP6, &XA_NAMED]);
        let mut g = game();
        // source [T-XAN (under, NAMED "X Antibody"), OPP6 (top, Red Lv.6)] → reduce by 2.
        g.players[0].battle.push(stack_of(1, &["T-XAN", "T-OPP6"]));
        g.players[0].hand = vec!["BT10-086".into()];
        g.players[0].deck = vec!["T-OPP6".into(); 5];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT10-086"),
            "digivolved into Omnimon X"
        );
        // line cost 7 − 2 = 5 paid.
        assert_eq!(
            before - crate::memory_from(c, 0),
            5,
            "cost reduced by 2 (7→5)"
        );
    }

    // … and an [X-Antibody]-TRAIT (differently named) under-card does NOT: the full cost is paid.
    #[test]
    fn trait_only_source_does_not_reduce_digivolve_cost() {
        let reg = Registry::new(vec![&CARD, &OPP6, &XA_TRAIT_ONLY]);
        let mut g = game();
        g.players[0].battle.push(stack_of(1, &["T-XAT", "T-OPP6"]));
        g.players[0].hand = vec!["BT10-086".into()];
        g.players[0].deck = vec!["T-OPP6".into(); 5];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT10-086"),
            "digivolved into Omnimon X"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            7,
            "the [X-Antibody] TRAIT is not the card NAMED [X Antibody] — full cost 7"
        );
    }

    #[test]
    fn m6_cost_places_under_and_trashes_one_security() {
        // Drive the M6 box via `[When Digivolving]`: place an X-Antibody under-card to the deck
        // bottom, reveal all opp security, trash 1, restore the rest face-down + shuffle. The
        // digivolve path (rather than an attack at the player) isolates the M6 box's single
        // security trash from the attack-checkpoint's own security loss.
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6, &XA_UNDER, &SECF]);
        let mut g = game();
        // p0 source = a Red Lv.6 over an X-Antibody under-card (matches the digivolve line + supplies
        // the M6 cost material that survives below Omnimon X after digivolution).
        g.players[0].battle.push(stack_of(1, &["T-XAU", "T-OPP6"]));
        g.players[0].hand = vec!["BT10-086".into()];
        g.players[0].deck = vec!["T-OPP5".into(); 5];
        g.players[1].security = vec![
            crate::SecCard::down("T-SECF".into()),
            crate::SecCard::up("T-OPP6".into()),
            crate::SecCard::down("T-SECF".into()),
        ];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // effect[1] mass-return uses no pick; effect[2] M6 box: yes to pay, pick the cost
                // under-card, then trash a revealed security.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The reveal-all-security trash pick is a ChooseMode (label-per-revealed-card),
                // answered by Number — trash the revealed card at index 1 (the face-up T-OPP6).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The M6 cost placed the X-Antibody under-card (T-XAU) at the deck BOTTOM (index 0). The deck
        // COUNT is unchanged: the §8-1 digivolution draw removed one card (−1) and the cost added one
        // (+1), so assert the bottom card's identity instead of the length.
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-XAU"),
            "the X-Antibody under-card went to the deck bottom (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.stack().contains(&"T-XAU".to_string())),
            "the cost under-card left Omnimon X's digivolution cards"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "exactly one opp security card trashed"
        );
        assert!(
            c.players[1].security.iter().all(|s| !s.faceup),
            "the restored security cards are all face down"
        );
    }

    // The M6 cost pool is "1 [X Antibody] or level 6 card": a NAMED "X Antibody" under-card that is
    // NOT level 6 pays it, and an [X-Antibody]-TRAIT under-card that is not level 6 does NOT (the
    // §15-7-2 unpayable cost skips the box without even offering its gate).
    #[test]
    fn m6_cost_pool_is_name_or_level6_not_the_trait() {
        for (under, payable) in [("T-XAN", true), ("T-XAT", false)] {
            let reg = Registry::new(vec![&CARD, &OPP5, &OMNI5, &XA_NAMED, &XA_TRAIT_ONLY, &SECF]);
            let mut g = game();
            // A Lv.5 [Omnimon] top (special line) so the under-card under test is the ONLY M6 cost
            // candidate — a Lv.6 former top would pay the cost on its level alone.
            g.players[0].battle.push(stack_of(1, &[under, "T-OM5"]));
            g.players[0].hand = vec!["BT10-086".into()];
            g.players[0].deck = vec!["T-OPP5".into(); 5];
            g.players[1].security = vec![
                crate::SecCard::down("T-SECF".into()),
                crate::SecCard::down("T-SECF".into()),
            ];
            let sec_before = g.players[1].security.len();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                if !payable {
                    assert!(
                        !matches!(kind, DecisionKind::YesNo),
                        "{under}: an unpayable §15-7 cost never offers the M6 gate"
                    );
                }
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            assert_eq!(
                c.players[0].deck.first().map(|card| card.as_str()) == Some(under),
                payable,
                "{under}: paid-to-deck-bottom == eligible-as-M6-cost"
            );
            assert_eq!(
                c.players[1].security.len() == sec_before - 1,
                payable,
                "{under}: the security trash only happens when the cost was payable"
            );
        }
    }

    // §15-7-2: the deck-bottom placement is the COST of the reveal, not a sibling op in the same
    // batch — in one batch a barred placement would still buy the reveal. The observable proof is
    // the §15-7-5 note: with the opponent's security stack empty the cost is paid and the reveal
    // lands nothing, which only a `Paid` chain records (an `Ops` batch has no cost to record).
    #[test]
    fn the_placement_is_a_cost_so_a_reveal_that_lands_nothing_is_recorded_as_paid_for_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6, &XA_UNDER]);
        let mut g = game();
        g.players[0].battle.push(stack_of(1, &["T-XAU", "T-OPP6"]));
        g.players[0].hand = vec!["BT10-086".into()];
        g.players[0].deck = vec!["T-OPP5".into(); 5];
        // The opponent holds no security cards and no Digimon: nothing for either box to do.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the M6 cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-XAU"),
            "the cost was paid: the under-card is at the deck bottom"
        );
        let notes = e.notes();
        assert!(
            notes.iter().any(|n| n.card.as_deref() == Some("BT10-086")
                && n.kind == crate::NoteKind::PaidForNothing),
            "§15-7-5: the cost went through and the reveal after it did nothing: {notes:?}"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed in full — no §15-7-2 line"
        );
    }
}
