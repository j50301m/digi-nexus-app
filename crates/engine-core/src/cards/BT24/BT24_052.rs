//! BT24-052 Keramon (X Antibody)（ケラモンX抗体） — Digimon / Black / Lv.3 / DP 3000 / play 4 / Rookie / Unknown /
//!   [Unidentified]/[X Antibody].
//! Digivolve: Black Lv.2: Cost 1.
//! [Special Digivolution Condition] [Digivolve] [Keramon]: Cost 0
//! [Effect]
//!   [When Moving] [When Digivolving] You may play 1 [Diaboromon] Token without paying the cost.
//!     (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Diaboromon] in its text would leave the
//!     battle area, by deleting 1 of your other [Diaboromon], it doesn't leave.
//! [Security] (none)
//! Q&A: Q5642 — "a card with [X] in its text" = the specified text/icon anywhere in its name,
//!   traits, effects, inherited effects, (Rule), digivolution / DNA / DigiXros / burst / App
//!   Fusion / Link, or Assembly requirements.
//!
//! - trait canonical spelling: the [X Antibody] TRAIT is "X-Antibody" (hyphen; the space form is
//!   only ever a name suffix).
//!
//! References: §2-3-1-2, §6-4.

use crate::card_query::catalog::bt24_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_052::SURVIVE_GATE;
use crate::decision::prompt::catalog::bt24_052::SURVIVE_PICK;
use crate::decision::prompt::catalog::bt24_052::TOKEN_GATE;

/// The [Diaboromon] Token's registry key (the BT24_DiaboromonToken card file).
const DIABOROMON_TOKEN: &str = "BT24-DiaboromonToken";

/// `[When Moving]`/`[When Digivolving]`: you may play 1 [Diaboromon] Token for free.
fn may_play_token(ctx: &ActivationCtx) -> RunResult {
    if ctx.registry.get(DIABOROMON_TOKEN).is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: DIABOROMON_TOKEN.to_string(),
        count: 1,
    }]))
}

/// Inherited `[All Turns][OPT]` `When::WouldLeave` self-prevent: when the [Diaboromon]-text
/// carrier would leave, by deleting 1 of your other [Diaboromon], it doesn't leave.
static DIABOROMON_SURVIVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only
        }
        // "this Digimon with [Diaboromon] in its text" — the carrier's ACTIVE top. `LiveCard` is
        // instance-aware, so the primitive's own name half sees a renamed carrier (Q2080).
        if !top_card_def(ctx.game, ctx.registry, host)
            .is_some_and(|d| crate::card_query::catalog::bt24_052::TEXT_DIABOROMON.matches(&d))
        {
            return false;
        }
        // "by deleting 1 of your other [Diaboromon]" — your OTHER Digimon named [Diaboromon].
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SURVIVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|i| ctx.matches_name(i, &query::PRINTED_1))
                    .collect()
            },
            read: None,
            prompt: &SURVIVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-052",
    name: "ケラモンX抗体",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // [Special Digivolution Condition] "[Keramon]" = a bare-bracket exact-name line (§2-3-1-2).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ケラモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [When Digivolving]",
                "【移動時】【進化時】",
                "【移動時】【進化時】",
                "【移动时】【进化时】",
            )),
            text: PromptText::new(
                "[When Moving] [When Digivolving] You may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【移動時】【進化時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）トークン1体をコストを支払わずに登場できる。",
                "【移動時】【進化時】1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【移动时】【进化时】可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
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
                "[All Turns] [Once Per Turn] When this Digimon with [Diaboromon] in its text would leave the battle area, by deleting 1 of your other [Diaboromon], it doesn't leave.",
                "【お互いのターン】[ターンに1回]「ディアボロモン」の記述があるこのデジモンがバトルエリアを離れるとき、他の自分の「ディアボロモン」1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］有記載「超惡魔獸」的此數碼寶貝即將離開戰鬥區時，消滅我方1隻其他的「超惡魔獸」，即不會離開。",
                "【双方的回合】[每回合1次]当记述有“超恶魔兽”的此数码宝贝将要离开战斗区时，可消灭我方的另1只“超恶魔兽”，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_play_token(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_play_token(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &DIABOROMON_SURVIVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt24_diaboromontoken::CARD as TOKEN;

    static KERAMON: CardDef = CardDef {
        number: "T-KER",
        name: "ケラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DIABORO: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] moves a breeding Digimon to battle (the BT8-092 idiom) — drives
    // `Event::MovedToBattle` (`[When Moving]`) without a full unsuspend-phase turn cycle.
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn static_shape() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ケラモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(2) && r.cost == 1)
        );
        // Canonical hyphenated trait (the space form is a name suffix, never a trait).
        assert!(test_base_traits(&CARD).any(|t| t == "X抗体"));
        // Both the move and the digivolve timings are registered.
        assert!(CARD.effects.iter().any(|e| e.when == When::WhenMoving));
        assert!(CARD.effects.iter().any(|e| e.when == When::WhenDigivolving));
        // This card references [Diaboromon] in its text (its own inherited box).
        assert!(crate::TextRef::test_family(crate::TextFamily::Diaboromon).matches(&CARD));
    }

    // [When Digivolving]: digivolving over a [Keramon] (the cost-0 name line) offers the token.
    #[test]
    fn when_digivolving_plays_diaboromon_token() {
        let reg = Registry::new(vec![&CARD, &KERAMON, &TOKEN, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-KER"]));
        g.players[0].hand = vec!["BT24-052".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-DiaboromonToken")),
            "the [Diaboromon] Token entered the field"
        );
        assert_eq!(
            c.memory, 5,
            "the [Keramon] line costs 0 and the token play is free"
        );
    }

    // Inherited [All Turns][OPT]: a [Diaboromon]-named carrier (Keramon X buried) would be deleted
    // by an effect — by deleting the other [Diaboromon] (here: the Token) it doesn't leave.
    #[test]
    fn diaboromon_survives_by_deleting_the_token() {
        // A p1 [Main] deleter that targets the Diaboromon carrier at iid 1.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &DIABORO, &TOKEN, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts (p1 deletes p0's Diaboromon)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        // p0's Diaboromon (top) over Keramon X (the inherited survive box).
        g.players[0].battle.push(inst(1, &["BT24-052", "T-DIA"]));
        // p0's OTHER [Diaboromon] — the Token (its name is "Diaboromon").
        g.players[0].battle.push(inst(2, &["BT24-DiaboromonToken"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Diaboromon carrier survived"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [Diaboromon] (the Token) was deleted as the cost"
        );
        // §4-21: a token leaves the GAME, never the trash.
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT24-DiaboromonToken".to_string())
        );
    }

    // Box coverage: [When Moving] (effect[0], same body as [When Digivolving]) — moving
    // Keramon X from the breeding area to the battle area offers the free [Diaboromon] Token.
    #[test]
    fn when_moving_plays_diaboromon_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &MOVE_TRIGGER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["BT24-052"]));
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-DiaboromonToken")),
            "the [Diaboromon] Token entered the field"
        );
    }

    // §15-7-2 (Q5599): the [Diaboromon] Token can't be deleted by effects, so the survive
    // cost goes unpaid and the carrier is deleted after all.
    #[test]
    fn an_undeletable_token_lets_the_carrier_be_deleted() {
        static DEL2: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &DIABORO, &TOKEN, &DEL2]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-052", "T-DIA"]));
        let mut sac = inst(2, &["BT24-DiaboromonToken"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 15, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune Token survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier was deleted"
        );
    }
}
