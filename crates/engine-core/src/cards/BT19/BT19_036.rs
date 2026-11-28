//! BT19-036 Wizardmon (X Antibody)（ウィザーモンX抗体） — Digimon / Yellow·Purple / Lv.4 / DP 6000 / play 6 / Champion /
//!   Data / [Wizard]·[X-Antibody]·[Witchelny].
//! Digivolve: Yellow Lv.3: Cost 3 / Purple Lv.3: Cost 3 (the two single-colour OR lines of the printed
//!   "Yellow/Purple" requirement, §4-24 — NEVER one `&[Yellow,Purple]` AND line). PLUS [Special
//!   Digivolution Condition] [Digivolve] [Wizardmon]: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] Add your top security card to the hand. Then, if [Wizardmon] or
//!     [X Antibody] is in this Digimon's digivolution cards, you may place 1 use cost 5 or lower
//!     yellow or purple Option card from your hand as the bottom security card.
//! [Inherited] [All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny]
//!   trait would leave the battle area by your opponent's effects, by trashing your top security card,
//!   it doesn't leave.
//! [Security] (none)
//! Q&A: Q3091 — the placeable card is a yellow Option ≤5 OR a purple Option ≤5. Q3092 — the inherited
//!   box prevents the leave of a yellow Digimon carrying this card and the [Data] OR [Witchelny] trait.
//!   Q3093 — you may still do the place-Option part even when your security stack is empty (you can't
//!   add the top card to hand then, but the second clause is independent).
//!
//! - X-Antibody: the canonical trait is `"X-Antibody"` (HYPHEN); the card NAME is "Wizardmon (X
//!   Antibody)" (SPACE). Both brackets in "[Wizardmon] or [X Antibody] in digivolution cards" are
//!   BARE (JA 「進化元に「ウィザーモン」/「X抗体」がある」 — no 「特徴に」), so §2-3-1-2 makes both EXACT
//!   NAME references: Q1827/Q1829/Q1834 ("you must have a card whose NAME is either […] or
//!   [X Antibody] … Having a card with [X Antibody] in its traits doesn't count"). Neither the
//!   [X-Antibody] TRAIT nor a name that merely CONTAINS "Wizardmon"/"X Antibody" (e.g. this card
//!   itself, "Wizardmon (X Antibody)") qualifies. Scanned over the DIGIVOLUTION CARDS ONLY (stack
//!   below the top, §4-3-2), so a hard-played Wizardmon X (no under-cards) gates OFF.
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (one body, two self-triggers): (1) add the TOP
//!   security card to hand (skipped on empty security, Q3093); (2) the gated "you may place 1 yellow/
//!   purple Option (use cost ≤5) from hand as the BOTTOM security card" (face down). The Option
//!   candidates are read in step 2, off the hand the add produced (Q3093 makes the parts
//!   independent; the added card can itself be the placeable Option — the BT14-032 idiom).
//!
//! References: §2-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_036::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_036::PREVENT_GATE;

/// "[Wizardmon] or [X Antibody] is in this Digimon's DIGIVOLUTION CARDS" — two BARE brackets, so
/// §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834), scanned over the under-cards ONLY
/// (stack below the active top, §4-3-2).
fn wizardmon_or_x_antibody_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt19_036::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt19_036::NAME_EXACT_2)
}

/// A yellow OR purple Option card with a use cost (= play cost, §9-1-9) of 5 or lower (Q3091).
fn placeable_option(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && ctx
            .option_use_cost(ctx.controller, CardZone::Hand, &d)
            .matches(|cost| cost <= 5)
        && (d.option_has_color(Color::Yellow) || d.option_has_color(Color::Purple))
}

/// The carrier (host top) is "a yellow Digimon with the [Data] (attribute cell) or [Witchelny]
/// (type cell) trait" — §2-3-2 makes both cells traits, so one `base_traits` read covers both.
fn carrier_yellow_data_or_witchelny(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.has_color(Color::Yellow)
        && (crate::card_query::catalog::bt19_036::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_036::TRAIT_EXACT_2.matches(&d))
}

// [On Play] [When Digivolving]: add the top security card to hand; then, if [Wizardmon]/[X Antibody]
// is in the digivolution cards, you may place a yellow/purple Option (cost ≤5) as the bottom security.
/// (2) "Then, if [Wizardmon]/[X Antibody] is in this Digimon's digivolution cards, you may place 1
/// yellow/purple Option (cost ≤5) from hand as the BOTTOM security card." Independent of (1), Q3093;
/// reads the hand the add produced (§15-1-6).
fn place_option_from_hand(ctx: &Ctx, me: Iid) -> RunResult {
    if !wizardmon_or_x_antibody_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| placeable_option(ctx, d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: p,
            index,
            bottom: true,
            face_up: false,
        },
    ]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // (1) Add the top security card (Vec tail) to the hand (skipped on empty security, Q3093).
    let sec_len = ctx.game.security_len(p);
    let Some(top_index) = sec_len.checked_sub(1) else {
        return place_option_from_hand(ctx, me);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top_index],
        }],
        move |ctx, _applied| place_option_from_hand(ctx, me),
    ))
}

// Inherited [All Turns][Once Per Turn] (When::WouldLeave): when the carrier (a yellow Digimon with the
// [Data] attribute or [Witchelny] trait) would leave by the OPPONENT's effect, by trashing the
// controller's top security card, prevent the leave.
static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-trigger
        }
        // "by your opponent's effects" — exclude the controller's own effect and battle/rule leaves
        // (`by_player == None`).
        if by_player == Some(ctx.controller) || by_player.is_none() {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, me)
            .is_some_and(|d| carrier_yellow_data_or_witchelny(&d))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-036",
    name: "ウィザーモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Wizardmon]: Cost 0 (bare-name §2-3-1 line).
        DigivolveReq {
            name_exact: Some("ウィザーモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::WITCHELNY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Add your top security card to the hand. Then, if [Wizardmon] or [X Antibody] is in this Digimon's digivolution cards, you may place 1 use cost 5 or lower yellow or purple Option card from your hand as the bottom security card.",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、このデジモンの進化元に「ウィザーモン」/「X抗体」があるなら、自分の手札から、黄/紫の使用コスト5以下のオプションカード1枚をセキュリティの下に置ける。",
                "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌。之後，若此數碼寶貝的進化元中有「巫師獸」/「X抗體」，從我方手牌中，可將1張黃色/紫色消耗值5以下的行動卡放置在安全區下面。",
                "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，若此数码宝贝的进化源中存在“巫师兽”/“X抗体”，则可以从我方的手牌中，将1张费用不高于5的黄色/紫色选项卡牌置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny] trait would leave the battle area by your opponent's effects, by trashing your top security card, it doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「データ種」/「ウィッチェルニー」を持つ黄のこのデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］擁有「數據種」/「威徹爾尼」特徵黃色的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当拥有“数据种”/“威彻尔尼”特征的此黄色数码宝贝因对方的效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The base [Wizardmon] (the special-digivolve source) — becomes a digivolution card under 036.
    static WIZARDMON: CardDef = CardDef {
        number: "T-WIZ",
        name: "ウィザーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::WITCHELNY],
        ..CardDef::EMPTY
    };
    // The single fixture that is a FALSE POSITIVE under every wrong reading of the gate: its name
    // CONTAINS both "Wizardmon" and "X Antibody", and it carries the [X-Antibody] TRAIT — yet it is
    // named neither [Wizardmon] nor [X Antibody], so §2-3-1-2 (Q1827/Q1829/Q1834) excludes it.
    static WIZARDMON_X: CardDef = CardDef {
        number: "T-WIZX",
        name: "ウィザーモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Data,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", and with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A yellow Option, use cost 4 — placeable.
    static YOPT: CardDef = CardDef {
        number: "T-YOPT",
        name: "Yellowopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A blue Option, cost 2 — NOT placeable (wrong colour).
    static BOPT: CardDef = CardDef {
        number: "T-BOPT",
        name: "Blueopt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Witchelny] yellow carrier so a buried inherited Wizardmon X has its would-leave box live.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::WITCHELNY],
        ..CardDef::EMPTY
    };
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn x_antibody_trait_is_hyphenated() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "the trait is the hyphenated canonical form"
        );
        assert_eq!(
            CARD.name, "ウィザーモンX抗体",
            "the card NAME keeps the space"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウィザーモン") && r.cost == 0)
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [When Digivolving] from [Wizardmon] (cost 0): add top security to hand, then place a yellow
    // Option as the bottom security (gate satisfied — [Wizardmon] is now a digivolution card).
    #[test]
    fn digivolving_from_wizardmon_adds_security_and_places_option() {
        let reg = Registry::new(vec![&CARD, &WIZARDMON, &YOPT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-WIZ"])); // the [Wizardmon] source
        g.players[0].hand = vec!["BT19-036".into(), "T-YOPT".into()];
        g.players[0].deck = vec!["T-SEC".into()]; // §8-1-3 digivolve draw
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-YOPT").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The original top security card (T-SEC) was added to the hand.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "added top security to hand"
        );
        // The yellow Option is now the (face-down) bottom security card.
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-YOPT"),
            "the yellow Option became the bottom security card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YOPT"),
            "the Option left the hand"
        );
    }

    // Hard-played Wizardmon X (NO [Wizardmon]/[X-Antibody] under it): the place-Option gate is OFF
    // (the top security is still added to hand).
    #[test]
    fn hard_played_no_under_skips_place_option() {
        let reg = Registry::new(vec![&CARD, &YOPT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-036".into(), "T-YOPT".into()];
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut placed_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                placed_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !placed_gate,
            "no digivolution cards → the place-Option gate is never offered"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "top security still added to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YOPT"),
            "the Option stayed in hand"
        );
    }

    // §2-3-1-2 / Q1827: an under-card that merely CONTAINS the bracket text in its name and carries
    // the [X-Antibody] TRAIT satisfies NEITHER bracket — the place-Option gate must stay shut.
    #[test]
    fn lookalike_under_card_does_not_open_the_place_gate() {
        let reg = Registry::new(vec![&CARD, &WIZARDMON_X, &YOPT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-WIZX"]));
        g.players[0].hand = vec!["BT19-036".into(), "T-YOPT".into()];
        g.players[0].deck = vec!["T-SEC".into()]; // §8-1-3 digivolve draw
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        assert_eq!(
            gates, 0,
            "[X-Antibody] trait / a name merely CONTAINING the bracket is not a card NAMED \
             [Wizardmon] or [X Antibody] — the gate is never offered"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YOPT"),
            "the Option stayed in hand"
        );
    }

    // The other direction: a card whose NAME IS "X Antibody" (the BT9-109 Option) among the
    // digivolution cards DOES open the gate, even though it has no [X-Antibody] trait.
    #[test]
    fn x_antibody_named_under_card_opens_the_place_gate() {
        let reg = Registry::new(vec![&CARD, &WIZARDMON_X, &X_ANTIBODY, &YOPT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        // [X Antibody] buried under the Lv.3 source → after digivolving it is a digivolution card.
        g.players[0].battle.push(inst(1, &["T-XAB", "T-WIZX"]));
        g.players[0].hand = vec!["BT19-036".into(), "T-YOPT".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-YOPT").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-YOPT"),
            "the [X Antibody]-NAMED digivolution card opened the gate"
        );
    }

    // A blue Option is NOT placeable (wrong colour) — the gate finds no candidate.
    #[test]
    fn blue_option_not_placeable() {
        let game = Game::new();
        let registry = Registry::new(vec![&BOPT, &YOPT]);
        let ctx = Ctx::test_new(
            &game,
            &registry,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            !placeable_option(&ctx, LiveCard::loose(&BOPT)),
            "blue Option is not yellow/purple"
        );
        assert!(
            placeable_option(&ctx, LiveCard::loose(&YOPT)),
            "yellow cost-4 Option is placeable"
        );
    }

    // Inherited [All Turns]: an opponent effect deletes the carrier → trash top security → no leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_DELETE, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Wizardmon X buried under a [Witchelny] yellow top → its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT19-036", "T-CAR"]));
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: trash top security to prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did NOT leave"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
    }

    // Regression: "this yellow Digimon" is the carrier's CURRENT colour. A printed-blue
    // [Witchelny] carrier an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Digimon —
    // the prevent is offered and the leave is stopped. (The printed read answered "blue" and let it
    // leave.)
    #[test]
    fn inherited_prevents_for_a_carrier_that_is_yellow_only_by_effect() {
        static BLUE_CARRIER: CardDef = CardDef {
            number: "T-BCAR",
            name: "Bluecarriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::WITCHELNY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_CARRIER, &OPP_DELETE, &SEC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        let mut carrier = inst(1, &["BT19-036", "T-BCAR"]); // printed BLUE
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(carrier);
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Bool(true)],
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier is yellow NOW ⇒ the prevent was offered ⇒ it did NOT leave"
        );
    }

    // §15-1-6 / §3-1-2-2-1 (A−): the Option list is read off the hand the add PRODUCED — a
    // placeable Option face down in security is not a candidate before it moves.
    #[test]
    fn the_place_list_never_reads_the_face_down_security_card() {
        let reg = Registry::new(vec![&CARD, &WIZARDMON, &YOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-WIZ", "BT19-036"]));
        g.players[0].hand = vec![];
        g.players[0].security = vec![SecCard::down("T-YOPT".into())];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT19-036".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step add-then-place shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                ..
            }]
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
            "on the pre-move board the hand is empty — the face-down security card is no candidate"
        );
    }
}
