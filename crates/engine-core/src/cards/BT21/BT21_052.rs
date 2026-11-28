//! BT21-052 Examon (X Antibody)（エグザモンX抗体） — Digimon / Green·Red·Blue / Lv.7 / DP 16000 / play 16 / Mega / Data /
//!   [Holy Warrior]·[X-Antibody]·[Royal Knight].
//! Digivolve: Green/Red/Blue Lv.6: Cost 6 (the THREE single-colour OR lines, §4-24). PLUS
//!   [Special Digivolution Condition] [Digivolve] [Examon]: Cost 2.
//! [Effect]
//!   ＜Piercing＞ ＜Blocker＞ ＜Evade＞
//!   [When Digivolving] Suspend all of your opponent's Digimon and Tamers. Then, delete 1 of their
//!     suspended Digimon or Tamers.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, it unsuspends. Then, if [Examon] or
//!     [X Antibody] is in this Digimon's digivolution cards, trash your opponent's top security card.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! References: Q1827, Q1829, Q1834, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_052::DELETE_PICK;

/// The opponent's battle-area Digimon + Tamers (face-up tops) — the mass-suspend pool and (after the
/// suspend) the deletion candidate set.
fn opponent_digimon_and_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

fn delete_suspended_opponent(ctx: &Ctx) -> RunResult {
    let targets: Vec<Iid> = opponent_digimon_and_tamers(ctx)
        .into_iter()
        .filter(|iid| is_suspended(ctx.game, iid))
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let targets = opponent_digimon_and_tamers(ctx);
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let ops: Vec<Op> = Simultaneous::Suspend { targets }.into_ops();
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_suspended_opponent(ctx)
    }))
}

/// "[Examon] or [X Antibody] is in this Digimon's digivolution cards" — two BARE brackets, so
/// §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834), scanned over the under-stack (strictly
/// below the active top).
fn dv_has_examon_or_xantibody(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt21_052::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt21_052::NAME_EXACT_2)
}

fn trash_security_after_unsuspend(ctx: &Ctx, me: Iid) -> RunResult {
    if !dv_has_examon_or_xantibody(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

fn when_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    // "it unsuspends" (mandatory), THEN read the current digivolution cards for the conditional
    // security trash. The tail is not a payment condition.
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |ctx, _| trash_security_after_unsuspend(ctx, me),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-052",
    name: "エグザモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        // Tri-colour Green·Red·Blue Lv.6 cost-6 = THREE single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Examon]: Cost 2.
        DigivolveReq {
            name_exact: Some("エグザモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Piercing, Property::Blocker, Property::Evade],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend all of your opponent's Digimon and Tamers. Then, delete 1 of their suspended Digimon or Tamers.",
                "【進化時】相手のデジモンとテイマー全てをレストさせる。その後、レスト状態の相手のデジモン/テイマー1体を消滅させる。",
                "【進化時】使對方的數碼寶貝和馴獸師全數休息。之後，消滅對方1隻休息狀態的數碼寶貝/馴獸師。",
                "【进化时】将对方的所有数码宝贝和驯兽师转换为休息状态。此后，消灭对方1只休息状态的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, it unsuspends. Then, if [Examon] or [X Antibody] is in this Digimon's digivolution cards, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンをアクティブにする。その後、このデジモンの進化元に「エグザモン」/「X抗体」があるなら、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，將此數碼寶貝置為活動狀態。之後，若此數碼寶貝的進化元中有「艾克薩獸」/「X抗體」，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将此数码宝贝转换为活跃状态。此后，若此数码宝贝的进化源中存在“艾可萨兽”/“X抗体”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| when_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMON6: CardDef = CardDef {
        number: "T-EX6",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the gate at once: its name CONTAINS both
    // "Examon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named neither
    // [Examon] nor [X Antibody], so §2-3-1-2 (Q1827/Q1829/Q1834) excludes it.
    static EXAMON_X: CardDef = CardDef {
        number: "T-EXX",
        name: "エグザモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OPP_DIGI: CardDef = CardDef {
        number: "T-OD",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A test source whose [Main] suspends iid 1 (drives the WhenSuspended box without a battle).
    fn suspend_one(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
            iid: _ctx.game.test_reference(1),
        }]))
    }
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspender",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn data_lines() {
        // Tri-colour digivolve = three single-colour OR lines (never an AND multi-colour line).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("エグザモン") && r.cost == 2)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "trait is the HYPHEN form"
        );
        assert!(crate::test_name_is(&CARD, "エグザモンX抗体"));
        assert!(CARD.properties.contains(&Property::Evade));
    }

    // [When Digivolving]: suspend all opponent Digimon + Tamers, then delete 1.
    #[test]
    fn digivolving_mass_suspends_then_deletes() {
        let reg = Registry::new(vec![&CARD, &EXAMON6, &OPP_DIGI, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-EX6"], false)); // Examon source (name_exact, cost 2)
        g.players[0].hand = vec!["BT21-052".into()];
        g.players[0].deck = vec!["T-OD".into()]; // §8-1-3 draw fodder
        g.players[1].battle.push(inst(10, &["T-OD"], false));
        g.players[1].battle.push(inst(11, &["T-OT"], false)); // a Tamer (also suspended + deletable)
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11])) // delete the Tamer
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp Digimon suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Tamer deleted"
        );
    }

    // [All Turns] WhenSuspended: a suspended Examon unsuspends + (with [X-Antibody] in dv) trashes
    // the opponent's top security card.
    #[test]
    fn when_suspended_unsuspends_and_trashes_security() {
        let reg = Registry::new(vec![&CARD, &EXAMON6, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 5;
        g.next_iid = 50;
        // Examon on top of an [X-Antibody] Examon dv card → the conditional security trash fires.
        g.players[0]
            .battle
            .push(inst(1, &["T-EX6", "BT21-052"], false));
        g.players[0].battle.push(inst(2, &["T-SUS"], false));
        g.players[1].security = vec!["T-EX6".into(), "T-EX6".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Examon unsuspended"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "opponent's top security trashed"
        );
    }

    /// Runs the WhenSuspended box over `under` (the digivolution cards below this card) and reports
    /// whether the conditional security trash fired.
    fn security_trashed_with_under(under: &[&str], extra: Vec<&'static CardDef>) -> bool {
        let mut defs: Vec<&'static CardDef> = vec![&CARD, &SUSPENDER];
        defs.extend(extra);
        let reg = Registry::new(defs);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 5;
        g.next_iid = 50;
        let mut stack: Vec<&str> = under.to_vec();
        stack.push("BT21-052");
        g.players[0].battle.push(inst(1, &stack, false));
        g.players[0].battle.push(inst(2, &["T-SUS"], false));
        g.players[1].security = vec!["T-SUS".into(), "T-SUS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        e.committed().players[1].security.len() < 2
    }

    // §2-3-1-2 / Q1827: a digivolution card that merely CONTAINS the bracket text and carries the
    // [X-Antibody] TRAIT satisfies NEITHER bracket; a card NAMED exactly "X Antibody" does.
    #[test]
    fn security_trash_needs_an_exactly_named_digivolution_card() {
        assert!(
            !security_trashed_with_under(&["T-EXX"], vec![&EXAMON_X]),
            "the [X-Antibody] trait / a name merely CONTAINING [Examon] is not a card NAMED \
             [Examon] or [X Antibody]"
        );
        assert!(
            security_trashed_with_under(&["T-XAB", "T-EXX"], vec![&EXAMON_X, &X_ANTIBODY]),
            "a card NAMED exactly \"X Antibody\" satisfies the bracket"
        );
    }
}
