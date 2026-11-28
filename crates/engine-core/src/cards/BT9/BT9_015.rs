//! BT9-015 MetalGreymon (X Antibody)（メタルグレイモンX抗体） — Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Cyborg]/[X Antibody], Vaccine.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [MetalGreymon]
//!         [When Digivolving] This Digimon gains ＜Security Attack +1＞ (This Digimon checks 1
//!           additional security card) until the end of your opponent's turn. Then, if this Digimon
//!           has [MetalGreymon] or [X Antibody] in its digivolution cards, this Digimon gets +3000 DP
//!           until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1808, Q1809.

use crate::card_query::catalog::bt9_015 as query;
use crate::cards::prelude::*;

/// Whether `iid` has a card NAMED [MetalGreymon] or [X Antibody] among its digivolution cards
/// (under-stack, strictly below the top). Q1808: a NAME match, NOT the trait.
fn has_named_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_METALGREYMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::UntilNextTurn,
        }],
        move |ctx, _| {
            Ok(if has_named_dv_card(ctx, me.clone()) {
                Outcome::Sequence(vec![Op::ModifyDp {
                    iid: me,
                    delta: 3000,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-015",
    name: "メタルグレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("メタルグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] This Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) until the end of your opponent's turn. Then, if this Digimon has [MetalGreymon] or [X Antibody] in its digivolution cards, this Digimon gets +3000 DP until the end of your opponent’s next turn.",
            "【進化時】次の相手のターン終了まで、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックする枚数+1）を得る。その後、このデジモンの進化元に「メタルグレイモン」か「X抗体」があるとき、次の相手のターン終了まで、このデジモンをDP+3000。",
            "【進化時】在下一個對方回合結束前，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認的張數+1）。之後，此數碼寶貝的進化元中有「機械暴龍獸」或「X抗體」時，在下一個對方回合結束前，此數碼寶貝的DP值+3000。",
            "【进化时】直到下个对方的回合结束为止，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。此后，当此数码宝贝的进化源中存在“机械暴龙兽”或“X抗体”时，直到下个对方的回合结束为止，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METALGREY: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // From [MetalGreymon] (becomes a dv-card): gains ＜Security Attack +1＞ AND +3000 DP.
    #[test]
    fn digivolving_grants_secatk_and_dp_with_named_dv_card() {
        let reg = Registry::new(vec![&CARD, &METALGREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-MG"])); // MetalGreymon source → a dv-card
        g.players[0].hand = vec!["BT9-015".into()];
        g.players[0].deck = vec!["T-MG".into()];
        let mut e = Engine::new(g, &reg);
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
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "＜Security Attack +1＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000 + 3000,
            "+3000 DP with the named dv-card"
        );
    }

    // No [MetalGreymon]/[X Antibody] dv-card → ＜Security Attack +1＞ only, no +3000.
    #[test]
    fn digivolving_no_dp_without_named_dv_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-P4"])); // non-matching base → a dv-card
        g.players[0].hand = vec!["BT9-015".into()];
        g.players[0].deck = vec!["T-P4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "＜Security Attack +1＞ still granted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "no +3000 without a named dv-card"
        );
    }
}
