//! BT9-031 MetalGarurumon (X Antibody)（メタルガルルモンX抗体） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Cyborg]/[X Antibody], Data.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [MetalGarurumon]
//!         [When Digivolving] Unsuspend this Digimon, and it gains ＜Blocker＞ until the end of your
//!           opponent's turn.
//!         [Your Turn][Once Per Turn] When this Digimon becomes unsuspended, if [MetalGarurumon] or
//!           [X Antibody] is in its digivolution cards, return all of your opponent's Digimon with
//!           the lowest level to their owners' hands.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1829, Q1830.

use crate::cards::prelude::*;

fn when_digivolving_unsuspend_blocker(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Unsuspend { iid: me.clone() },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

fn on_unsuspend_return_lowest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Your Turn]" + "When THIS Digimon becomes unsuspended".
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    // "if [MetalGarurumon] or [X Antibody] is in its digivolution cards" — a NAME match (Q1829: the
    // [X Antibody] TRAIT does NOT satisfy "[X Antibody]" here).
    let has_under_name =
        name_in_under_cards(
            ctx,
            me.clone(),
            &crate::card_query::catalog::bt9_031::NAME_EXACT_1,
        ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt9_031::NAME_EXACT_2);
    if !has_under_name {
        return Ok(Outcome::Nothing);
    }
    // "return all of your opponent's Digimon with the LOWEST level" — snapshot opponent Digimon,
    // find the min printed level, return every opponent Digimon at that level (a Digimon with no
    // printed level — none in practice — is excluded from the extreme computation).
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let lowest = CardNumber::lowest(opp_digimon.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));

    if !lowest.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon with a level → nothing
    };
    let ops = Simultaneous::ReturnToHand {
        targets: opp_digimon
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    == lowest
            })
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT9-031",
    name: "メタルガルルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [MetalGarurumon].
        DigivolveReq {
            cost: 1,
            name_exact: Some("メタルガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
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
                "[When Digivolving] Unsuspend this Digimon, and it gains ＜Blocker＞ until the end of your opponent’s turn. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【進化時】このデジモンをアクティブにし、次の相手のターン終了まで、このデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンをレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【進化時】將此數碼寶貝置為活動狀態，在下一個對方回合結束前，此數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，使此數碼寶貝休息，並將攻擊對象變為此數碼寶貝）。",
                "【进化时】将此数码宝贝转换为活跃状态，且直到下个对方的回合结束为止，此数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended, if [MetalGarurumon] or [X Antibody] is in its digivolution cards, return all of your opponent’s Digimon with the lowest level to their owners’ hands.",
                "【自分のターン】[ターンに1回]このデジモンがアクティブになったとき、このデジモンの進化元に、「メタルガルルモン」か「X抗体」があるなら、最もLv.の低い相手のデジモン全てを手札に戻す。",
                "【我方回合】［每回合1次］此數碼寶貝為活動狀態時，此數碼寶貝的進化元中，若有「鋼鐵加魯魯獸」或「X抗體」，將對方全數Lv.最低的數碼寶貝放回手牌。",
                "【我方的回合】[每回合1次]当此数码宝贝转换为活跃状态时，若此数码宝贝的进化源中存在“钢铁加鲁鲁兽”或“X抗体”，将对方所有Lv.最低的数码宝贝放回到其手牌中。",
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
                run: |ctx| when_digivolving_unsuspend_blocker(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_unsuspend_return_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METALGARU: CardDef = CardDef {
        number: "T-MGB",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Carries the [X-Antibody] TRAIT on purpose while its NAME matches neither bracket:
    // that is what makes the "gate stays shut" assertions below discriminate a name read
    // from a trait read (Q1827) instead of merely proving "nothing qualifying is here".
    static PLAIN_BASE: CardDef = CardDef {
        number: "T-PB",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve from a suspended MetalGarurumon → unsuspend + gain ＜Blocker＞.
    #[test]
    fn digivolving_unsuspends_and_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &METALGARU, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-MGB"], true)); // suspended base
        g.players[0].hand = vec!["BT9-031".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        // The [When Digivolving] unsuspend happens; the [Your Turn] WhenUnsuspended box then fires
        // (no opponent Digimon → nothing to return). Drive any decisions to completion.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(!inst.suspended, "unsuspended on digivolve");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
    }

    // [Your Turn] WhenUnsuspended: with a [MetalGarurumon] under-card, the turn-start unsuspend sweep
    // returns ALL opponent Digimon at the lowest level (the two Lv.3s, not the Lv.4).
    #[test]
    fn unsuspend_returns_all_lowest_level_opponents() {
        let reg = Registry::new(vec![&CARD, &METALGARU, &LV3, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending; Pass hands over to p0 whose unsuspend phase runs
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        // p0: MetalGarurumon X over a [MetalGarurumon] base, SUSPENDED → unsuspends at p0's turn start.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-MGB", "BT9-031"], true));
        g.players[1].battle.push(stack_of(10, &["T-L3"], false)); // lowest
        g.players[1].battle.push(stack_of(11, &["T-L3"], false)); // lowest
        g.players[1].battle.push(stack_of(12, &["T-L4"], false)); // higher — stays
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p1's turn → p0's unsuspend phase fires the box
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // the return is mandatory + auto (no choice prompt)
        }
        let c = e.committed();
        assert_eq!(c.turn, 0, "it is now p0's turn");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 opponent returned"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 opponent returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.4 (not lowest) stays"
        );
    }

    // Name gate fails (under-card is a plain name) → no return at the unsuspend sweep.
    #[test]
    fn no_under_name_no_return() {
        let reg = Registry::new(vec![&CARD, &PLAIN_BASE, &LV3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-PB", "BT9-031"], true));
        g.players[1].battle.push(stack_of(10, &["T-L3"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        // BOUNDED on purpose: a rejected answer makes the engine re-ask, so an unbounded loop turns
        // a regression that OPENS the gate into a hang instead of a failure.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle, "the gate must not ask anything");
        let c = e.committed();
        assert_eq!(c.turn, 0);
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no return (under-name gate failed)"
        );
    }
}
