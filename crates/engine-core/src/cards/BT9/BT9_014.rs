//! BT9-014 WarGrowlmon (X Antibody)（メガログラウモンX抗体） — digimon / red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg]·[X Antibody].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕「メガログラウモン」から0
//! 【進化時】次の相手のターン終了まで、相手のデジモン2体に「【消滅時】メモリー-1。」の効果を与える。その後、このデジモンの進化元に、「メガログラウモン」か「X抗体」があるとき、DPの合計が6000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅できる。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt9_014 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_014::GRANT_PICK;

/// Whether `iid` has a card NAMED [WarGrowlmon] or [X Antibody] among its digivolution cards
/// (under-stack, strictly below the top). Q1807: a NAME match, NOT the trait.
fn has_named_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_WARGROWLMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let need = ctx.all_digimons(Filter::opponent_digimon()).len().min(2) as u8;
    if need > 0 {
        let targets =
            ctx.pick_digimons_prompt(Filter::opponent_digimon(), need, need, &GRANT_PICK)?;
        if !targets.is_empty() {
            return Ok(Outcome::then_sequence(
                vec![Op::GrantEffect {
                    targets,
                    source: "BT9-014".into(),
                    effect_idx: 1,
                    expires: Duration::UntilNextTurn,
                }],
                move |ctx, _| delete_after_grant(ctx, me),
            ));
        }
    }
    delete_after_grant(ctx, me)
}

fn delete_after_grant(ctx: &Ctx, me: Iid) -> RunResult {
    if !has_named_dv_card(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let cap = CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus());
    if ctx
        .all_digimons(Filter::opponent_digimon().max_dp(cap))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let chosen = ctx
        .optional_selection(&DELETE_PICK, |ctx| {
            ctx.pick_digimons_sum_capped_prompt(Filter::opponent_digimon(), cap, &DELETE_PICK)
        })?
        .unwrap_or_default();
    Ok(ops_or_nothing(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

fn granted_on_deletion_lose_memory(ctx: &Ctx) -> RunResult {
    // The granting controller loses 1 memory when the recipient is deleted.
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-014",
    name: "メガログラウモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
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
            name_exact: Some("メガログラウモン"),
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
                "[When Digivolving] Until the end of your opponent's turn, 2 of their Digimon gain \"[On Deletion] Lose 1 memory.\" Then, if [WarGrowlmon] or [X Antibody] is in this Digimon's digivolution cards, choose any number of your opponent's Digimon whose total DP adds up to 6000 or less and delete them.",
                "【進化時】次の相手のターン終了まで、相手のデジモン2体に「【消滅時】メモリー-1。」の効果を与える。その後、このデジモンの進化元に、「メガログラウモン」か「X抗体」があるとき、DPの合計が6000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅できる。",
                "【進化時】在下一個對方回合結束前，造成對方2隻數碼寶貝「【消滅時】記憶體-1」的效果。之後，此數碼寶貝的進化元中，有「大古拉獸」或「X抗體」時，選擇對方DP值合計6000以下的數碼寶貝，可以消滅全數所選擇的數碼寶貝。",
                "【进化时】直到下个对方的回合结束为止，给与对方的2只数码宝贝“【消灭时】内存值-1”效果。此后，当此数码宝贝的进化源中存在“大古拉兽”或“X抗体”时，可以选择对方DP合计不高于6000的数码宝贝，消灭所有被选中的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Lose 1 memory.",
                "【消滅時】メモリー-1。",
                "【消滅時】記憶體-1",
                "【消灭时】内存值-1",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_lose_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WARGROWL: CardDef = CardDef {
        number: "T-WG",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static DP3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from [WarGrowlmon]: grants 2 foes the [On Deletion] body, then (dv-card
    // present) deletes a ≤6000 subset — here both 3000 foes (total 6000).
    #[test]
    fn digivolves_grants_and_sum_deletes() {
        let reg = Registry::new(vec![&CARD, &WARGROWL, &DP3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-WG"])); // source = WarGrowlmon (becomes a dv-card)
        g.players[0].hand = vec!["BT9-014".into()];
        g.players[0].deck = vec!["T-WG".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-3K"]));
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
                // grant pick (exactly 2) — grant both foes.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                // sum-capped delete pick — delete both (total 6000 ≤ 6000).
                DecisionKind::ChooseDigimonSumCapped { options, .. } if options.contains(&10) => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .all(|i| !i.installed().is_empty()),
                        "both grants landed before deletion choice"
                    );
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both ≤6000 foes deleted"
        );
    }
}
