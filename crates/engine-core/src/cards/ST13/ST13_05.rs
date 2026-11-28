//! ST13-05 Durandamon（デュランダモン） — Red Digimon, Lv.6, DP 11000, play cost 11, Mega,
//! [Holy Sword]/[Legend-Arms], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Red OR Black.
//! Effect: [Your Turn][Once Per Turn] When one of your effects places a digivolution card under
//!         this Digimon, this Digimon gets +3000 DP and ＜Security Attack +1＞ for the turn.
//!         [When Attacking] Reveal the top 3 cards of your deck. You may play 1 Digimon card with
//!         [Legend-Arms] in its traits and a play cost of 7 or less among them without paying its
//!         memory cost. Place the rest at the bottom of your deck in any order.
//! Inherited: [Your Turn] While this Digimon is [RagnaLoardmon], it doesn't activate [Security]
//!            effects on Option cards it checks.
//! Security: (none)

use crate::card_query::catalog::st13_05 as query;
use crate::cards::prelude::*;

fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When ONE OF YOUR EFFECTS places a digivolution card under THIS Digimon."
    match ctx.event.clone() {
        Event::UnderPlaced { host, by, .. } if host == self_iid && by == ctx.controller => {
            Ok(Outcome::Sequence(vec![
                Op::ModifyDp {
                    iid: self_iid.clone(),
                    delta: 3000,
                    duration: Duration::ThisTurn,
                },
                Op::GrantKeyword {
                    targets: vec![self_iid],
                    keyword: Kw::SecurityAttack(1),
                    duration: Duration::ThisTurn,
                },
            ]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

fn when_attacking_reveal(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(
        ctx,
        3,
        RevealRest::DeckBottom,
        false,
        |argument_0| {
            legend_arms_digimon_le7(
                argument_0,
                &crate::card_query::catalog::st13_05::TRAIT_EXACT_1,
            )
        },
        |_| Ok(Outcome::Sequence(Vec::new())),
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST13-05",
    name: "デュランダモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_SWORD, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Reveal the top 3 cards of your deck. You may play 1 Digimon card with [Legend-Arms] in its traits and a play cost of 7 or less among them without paying its memory cost. Place the rest at the bottom of your deck in any order.",
                "【アタック時】自分のデッキの上から3枚オープンする。その中の特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。",
                "【攻擊時】從我方卡組最上面翻開3張卡片。其中1張擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【攻击时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“Legend-Arms”特征的登场费用不高于7的数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects places a digivolution card under this Digimon, this Digimon gets +3000 DP and ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【自分のターン】[ターンに1回]自分の効果でこのデジモンの進化元が増えたとき、このターンの間、このデジモンをDP+3000し、≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）を得る。",
                "【我方回合】［每回合1次］因我方的效果增加此數碼寶貝的進化元時，在這個回合，此數碼寶貝的DP值+3000，並獲得《安全區攻擊+1》（此數碼寶貝進行確認的張數+1）。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因我方的效果而增加时，本回合中，此数码宝贝的DP+3000，并获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_under_placed(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_reveal(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| d.matches_name(&query::PRINTED_1))
            },
            grants: &[Modifier::SuppressCheckedOptionSecurity],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An actor whose [Main] places iid 20 (SRC) under iid 10 (Durandamon).
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(20),
                            host: _ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static LA3: CardDef = CardDef {
        number: "T-LA3",
        name: "LegendArms3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static RAGNA: CardDef = CardDef {
        number: "T-RAGNA",
        name: "ラグナロードモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OTHER7: CardDef = CardDef {
        number: "T-OTHER7",
        name: "Other7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn under_placed_buffs_dp_and_security_attack() {
        let reg = Registry::new(vec![&CARD, &SRC, &PLACER, &LA3, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["ST13-05"])); // Durandamon (the host)
        g.players[0].battle.push(stack_of(20, &["T-SRC"])); // the source to place under it
        let mut actor = stack_of(30, &["T-PLACER"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let dura = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("Durandamon alive");
        assert!(
            dura.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(3000)))
        );
        assert!(
            dura.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(1))))
        );
    }

    #[test]
    fn when_attacking_reveals_three_and_plays_a_legend_arms() {
        let reg = Registry::new(vec![&CARD, &SRC, &PLACER, &LA3, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        let mut atk = stack_of(10, &["ST13-05"]);
        atk.played_this_turn = false;
        g.players[0].battle.push(atk);
        // top 3 = LA3 (offset0), SRC, SRC.
        g.players[0].deck = vec!["T-SRC".into(), "T-SRC".into(), "T-LA3".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        // The [When Attacking] reveal asks which (if any) revealed card to play.
        assert_eq!(r, StepResult::AwaitDecision);
        r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0])); // play the Legend-Arms (offset 0)
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let p0 = &e.committed().players[0];
        assert!(
            p0.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LA3"))
        );
        // The other two revealed cards went to the deck bottom (not the hand).
        assert!(p0.hand.is_empty());
    }

    #[test]
    fn inherited_suppress_only_under_ragnaloardmon() {
        let reg = Registry::new(vec![&CARD, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Durandamon as a digivolution card under a RagnaLoardmon top.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST13-05", "T-RAGNA"]));
        // … and under a non-RagnaLoardmon top (control).
        g.players[0]
            .battle
            .push(stack_of(2, &["ST13-05", "T-OTHER7"]));
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, true);
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 2, false);
        let under_ragna = crate::collect_modifiers(&g, &reg, 1);
        let under_other = crate::collect_modifiers(&g, &reg, 2);
        assert!(under_ragna.contains(&Modifier::SuppressCheckedOptionSecurity));
        assert!(!under_other.contains(&Modifier::SuppressCheckedOptionSecurity));
    }
}
