//! BT13-017 Jesmon（ジエスモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Mega / Data / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: 【登場時】【進化時】DPの合計が6000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。他の自分のデジモン1体ごとに、このDP消滅効果の上限+2000。【お互いのターン】名称に「シスタモン」を含むか、特徴に「ロイヤルナイツ」を持つ他の自分のデジモン1体ごとに、自分のデジモン全てをDP+1000。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt13_017 as query;

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_017::DELETE_PICK;

/// "your OTHER Digimon" count for the +2000 cap bonus — every field Digimon you control except
/// the one resolving this effect (`ctx.self_iid`).
fn other_digimon_count(ctx: &Ctx) -> i32 {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| Some(iid) != ctx.self_iid.as_ref())
        .count() as i32
}

fn delete_up_to_cap(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(6000_i32).plus(CardNumber::new(other_digimon_count(ctx)).times(2000));
    let picked = ctx.pick_digimons_sum_capped_prompt(
        Filter::opponent_digimon(),
        cap.plus(ctx.dp_deletion_cap_bonus()),
        &DELETE_PICK,
    )?;
    if picked.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: picked }.into_ops(),
    ))
}

/// "a [Sistermon]-name OR [Royal Knight]-trait Digimon" (read on a printed digivolution-top def).
fn sistermon_or_rk(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_name(&query::PRINTED_1)
            || crate::card_query::catalog::bt13_017::TRAIT_EXACT_1.matches(&d))
}
pub static CARD: CardDef = CardDef {
    number: "BT13-017",
    name: "ジエスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Choose any number of your opponent's Digimon so that their DP total is up to 6000 and delete them. For each of your other Digimon, add 2000 to the maximum this DP-based deletion effect can delete.",
            "【登場時】【進化時】DPの合計が6000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。他の自分のデジモン1体ごとに、このDP消滅効果の上限+2000。",
            "【登場時】【進化時】選擇對方DP值合計6000以下的數碼寶貝，消滅全數所選擇的數碼寶貝。我方每有1隻其他的數碼寶貝，此DP消滅效果的上限+2000。",
            "【登场时】【进化时】选择对方DP合计不高于6000的数码宝贝，消灭所有被选中的数码宝贝。我方场上每存在1只其它的数码宝贝，此DP消灭效果的上限+2000。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_up_to_cap(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_up_to_cap(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Yours, |inst| {
                    Some(inst.iid()) != pctx.self_iid.clone()
                        && top_card_def(pctx.game, pctx.registry, inst.iid())
                            .is_some_and(|d| sistermon_or_rk(&d))
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP8: CardDef = CardDef {
        number: "T-O8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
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

    // [When Digivolving]: 1 other Digimon → cap 8000 (6000 + 2000). The 8000-DP opponent is exactly
    // at the cap → deletable.
    #[test]
    fn cap_scales_with_other_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE5, &ALLY, &OPP3, &OPP8]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-017".into()];
        g.players[0].battle.push(inst(1, &["T-B5"])); // Lv.5 red host
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // 1 OTHER Digimon → cap 8000
        g.players[0].deck = vec!["T-ALLY".into(); 3];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_cap = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } => {
                    saw_cap = dp_cap;
                    e.answer_choice(Answer::Iids(vec![11])) // delete the 8000 (== cap)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            saw_cap, 8000,
            "cap = 6000 + 2000·(1 other Digimon: the ally)"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "8000 deleted under cap 8000"
        );
    }

    // [On Play] (box #0, not [When Digivolving]'s #1): played from hand, the same DP-capped mass
    // delete fires.
    #[test]
    fn on_play_cap_scales_with_other_digimon() {
        let reg = Registry::new(vec![&CARD, &ALLY, &OPP3, &OPP8]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-017".into()];
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // 1 other Digimon → cap 8000
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_cap = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } => {
                    saw_cap = dp_cap;
                    e.answer_choice(Answer::Iids(vec![11])) // delete the 8000 (== cap)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            saw_cap, 8000,
            "cap = 6000 + 2000·(1 other Digimon: the ally)"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "8000 deleted under cap 8000"
        );
    }

    // [All Turns] persistent: 1 other Sistermon-name Digimon → all your Digimon +1000 DP.
    #[test]
    fn persistent_plus_dp_per_sistermon_or_rk() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &ALLY, &BASE5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-B5", "BT13-017"])); // Jesmon on top (the source; excluded from its own count)
        g.players[0].battle.push(inst(2, &["T-SIS"])); // 1 other Sistermon → +1000 to all
        g.players[0].battle.push(inst(3, &["T-ALLY"])); // a plain ally that benefits
        let c = &g;
        // From Jesmon's source count: the Sistermon is the ONE qualifying OTHER → +1000.
        // Jesmon base 11000 + 1000 = 12000.
        crate::persistent_test_support::assert_dp_zero_boundary(c, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "Jesmon gets the team +1000"
        );
        // The plain ally base 3000 + 1000 = 4000.
        crate::persistent_test_support::assert_dp_zero_boundary(c, &reg, 3, 4000);
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            4000,
            "ally gets the team +1000"
        );
        // The Sistermon base 5000 + 1000 = 6000.
        crate::persistent_test_support::assert_dp_zero_boundary(c, &reg, 2, 6000);
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            6000,
            "Sistermon also benefits"
        );
    }

    // No qualifying other Digimon → no team bonus.
    #[test]
    fn persistent_no_bonus_without_sistermon_or_rk() {
        let reg = Registry::new(vec![&CARD, &ALLY, &BASE5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-B5", "BT13-017"])); // Jesmon on top; it's RK but the source → excluded
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // plain — not Sistermon/RK
        let c = &g;
        crate::persistent_test_support::assert_dp_zero_boundary(c, &reg, 1, 11000);
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "no qualifying other → no bonus"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(c, &reg, 2, 3000);
        assert_eq!(crate::effective_dp(c, &reg, 2), 3000, "ally unchanged");
    }
}
