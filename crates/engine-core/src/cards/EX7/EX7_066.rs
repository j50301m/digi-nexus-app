//! EX7-066 Chaos Triangular（ケイオストライアングラー） — option / red / Lv.— / DP — / play 6 / — / — / [Three Musketeers].
//! Digivolve: (none).
//! Effect: このカードが進化元から効果で破棄されたとき、相手のターン終了まで、自分のデジモン1体をDP+3000。特徴に「三銃士」を持つ自分のデジモンがいる間、このカードは色条件を無視できる。【メイン】DP9000以下の相手のデジモン1体を消滅させる。特徴に「三銃士」を持ち、名称の異なる自分のデジモン1体ごとに、このDP消滅効果の上限+3000。その後、このカードを特徴に「三銃士」を持つ自分のデジモン1体の進化元の下に置く。
//! Inherited: (none)
//! Security: 【セキュリティ】DP12000以下の相手のデジモン1体を消滅させる。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_066::MAIN_DELETE_PICK;
use crate::decision::prompt::catalog::ex7_066::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::ex7_066::SECURITY_DELETE_PICK;
use crate::decision::prompt::catalog::ex7_066::TRASH_DP_PICK;

/// A [Three Musketeers] trait card (the §A7 rule-trait view).
fn three_musketeers(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex7_066::TRAIT_EXACT_1.matches(&def)
}

/// `color_waiver`: while the controller has a field [Three Musketeers]-trait Digimon
/// (`controls_field_digimon` already requires the top to be a field Digimon).
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        three_musketeers(d)
    })
}

/// The DISTINCT-NAMED count of the controller's battle-area [Three Musketeers] Digimon (§2-3-1-4: the
/// trailing " ACE" is stripped so an ACE copy dedups against its base name). Each top answers with
/// its CURRENT name set (a §15-12-2 rename replaces the identity; aliases count as shared names),
/// ACE-stripped; two Digimon sharing ANY current name count once.
fn distinct_named_3m_battle_count(ctx: &Ctx) -> usize {
    let mut groups: Vec<Vec<crate::NameIdentity<'_>>> = Vec::new();
    for iid in &ctx.all_digimons(Filter::your_digimon()) {
        let Some(top) = top_card_def(ctx.game, ctx.registry, iid) else {
            continue;
        };
        if !three_musketeers(&top) {
            continue;
        }
        let names: Vec<crate::NameIdentity<'_>> = ctx.game.name_identities(ctx.registry, iid);
        if names.is_empty() {
            continue;
        }
        if !groups.iter().any(|g| g.iter().any(|n| names.contains(n))) {
            groups.push(names);
        }
    }
    groups.len()
}

/// `When::ThisDigivolutionCardTrashed`: +3000 DP to 1 of your Digimon until the opponent's turn end.
/// In this self-in-trash reactor `ctx.controller` is the card's owner (the EX7-070 sibling convention),
/// so `Filter::your_digimon()` and `until_their_turn_end` resolve against the owner.
fn on_self_trashed(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &TRASH_DP_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Main]`: delete 1 opponent Digimon at (9000 + 3000 × distinct-named [3M]) DP or less, then place
/// THIS Option under 1 of your [Three Musketeers] Digimon.
fn main_body(ctx: &Ctx) -> RunResult {
    let threshold = CardNumber::new(9000_i32)
        .plus(CardNumber::new(distinct_named_3m_battle_count(ctx) as i32).times(3000));
    let deletes = match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(threshold.plus(ctx.dp_deletion_cap_bonus())),
        false,
        &MAIN_DELETE_PICK,
    )? {
        Some(iid) => vec![Op::Delete { iid }],
        None => Vec::new(),
    };
    if deletes.is_empty() {
        return place_under_three_musketeers(ctx);
    }
    Ok(Outcome::then_sequence(deletes, |ctx, _applied| {
        place_under_three_musketeers(ctx)
    }))
}

/// The post-delete "Then" host is read from the board the delete actually left.
fn place_under_three_musketeers(ctx: &Ctx) -> RunResult {
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| !d.is_token() && three_musketeers(&d))
        })
        .collect();
    if !hosts.is_empty()
        && let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon {
            host,
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[Security]`: delete 1 opponent Digimon with 12000 DP or less.
fn security_body(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(12000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &SECURITY_DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX7-066",
    name: "ケイオストライアングラー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::THREE_MUSKETEERS],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with 12000 DP or less.",
                "【セキュリティ】DP12000以下の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻DP值12000以下的數碼寶貝。",
                "【安防】消灭对方1只DP不高于12000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's Digimon with 9000 DP or less. For each of your [Three Musketeers] trait Digimon with different names, add 3000 to this DP-deletion effect's maximum. Then, place this card as the bottom digivolution card of 1 of your [Three Musketeers] trait Digimon.",
                "【メイン】DP9000以下の相手のデジモン1体を消滅させる。特徴に「三銃士」を持ち、名称の異なる自分のデジモン1体ごとに、このDP消滅効果の上限+3000。その後、このカードを特徴に「三銃士」を持つ自分のデジモン1体の進化元の下に置く。",
                "【主要】消滅對方1隻DP值9000以下的數碼寶貝。我方每有1隻擁有「三槍手」特徵、名稱不同的數碼寶貝，此DP消滅效果的上限+3000。之後，將這張卡片放置在我方1隻擁有「三槍手」特徵的數碼寶貝的進化元下面。",
                "【主要】消灭对方1只DP不高于9000的数码宝贝。我方场上每存在1只拥有“三枪手”特征且名称不同的数码宝贝，此DP消灭效果上限+3000。此后，将此卡牌置于我方1只拥有“三枪手”特征的数码宝贝进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from digivolution cards, 1 of your Digimon gets +3000 DP until the end of your opponent's turn.",
                "このカードが進化元から効果で破棄されたとき、相手のターン終了まで、自分のデジモン1体をDP+3000。",
                "這張卡片因效果而從進化元中被廢除時，在對方回合結束前，我方1隻數碼寶貝的DP值+3000。",
                "当此卡牌因效果从进化源中被丢弃时，直到对方的回合结束为止，我方1只数码宝贝的DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_self_trashed(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Three Musketeers] Digimon (host / waiver source / count source).
    static MUSK_A: CardDef = CardDef {
        number: "T-MUSKA",
        name: "MusketAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black], // NOT red — only the waiver lets the red option be used
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static MUSK_B: CardDef = CardDef {
        number: "T-MUSKB",
        name: "MusketBmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // An opponent Digimon at 12000 DP (survives the [Main] 9000 base but dies once threshold ≥12000).
    static OPP12K: CardDef = CardDef {
        number: "T-OPP12K",
        name: "Opp12kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP9K: CardDef = CardDef {
        number: "T-OPP9K",
        name: "Opp9kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An opponent Digimon whose [Main] trashes the top digivolution card of one of your Digimon.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashTopDigivolution {
                                    iid: ctx.game.test_reference(iid),
                                    count: 1,
                                },
                            ]),
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Box coverage: effect[0] `When::ThisDigivolutionCardTrashed` — an opponent effect
    // trashes this Option out of a Digimon's digivolution cards, and the OWNER's Digimon gets
    // +3000 DP.
    #[test]
    fn trashed_from_digivolution_cards_grants_3000_dp() {
        let reg = Registry::new(vec![&CARD, &MUSK_A, &TRASHER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their [Main] does the trashing
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        // EX7-066 sits as the BOTTOM digivolution card under a [Three Musketeers] top.
        g.players[0].battle.push(inst(1, &["EX7-066", "T-MUSKA"]));
        g.players[1].battle.push(inst(10, &["T-TRASH"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 10 },
            &[
                Answer::Iids(vec![1]), // the trasher targets your stack
                Answer::Iids(vec![1]), // the +3000 DP recipient (your only Digimon)
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host still on the board");
        assert_eq!(
            host.stack(),
            vec!["T-MUSKA".to_string()],
            "the Option was trashed out of the digivolution cards"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX7-066".to_string()),
            "…and reached the owner's trash"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "7000 base + the +3000 the trashed Option handed out"
        );
    }

    // color_waiver: a [Three Musketeers] Digimon (even non-red) lets the Red option be used.
    #[test]
    fn waiver_lets_red_option_be_used() {
        let reg = Registry::new(vec![&CARD, &MUSK_A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-MUSKA"])); // black [Three Musketeers]
        g.players[0].hand = vec!["EX7-066".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // [Main] dynamic threshold: with TWO distinct-named [3M] Digimon, max = 9000 + 2×3000 = 15000, so a
    // 12000 opponent is deletable. Revert-proof: with the +3000-per-name term removed, 9000 < 12000 →
    // the 12000 Digimon is NOT a candidate.
    #[test]
    fn main_threshold_scales_with_distinct_named_musketeers() {
        let reg = Registry::new(vec![&CARD, &MUSK_A, &MUSK_B, &OPP12K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MUSKA"])); // distinct name #1 (host too)
        g.players[0].battle.push(inst(2, &["T-MUSKB"])); // distinct name #2
        g.players[0].hand = vec!["EX7-066".into()];
        g.players[1].battle.push(inst(20, &["T-OPP12K"])); // 12000 → deletable at threshold 15000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20])) // the delete pick
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) || options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // the place-under host pick
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 12000 Digimon was deleted (threshold 15000)"
        );
        // The Option was placed as the bottom dv card of a [Three Musketeers] host (iid 1).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("EX7-066"),
            "placed as the bottom dv card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX7-066"),
            "placed, not trashed"
        );
    }

    // [Main] base: with ONE [3M] Digimon (host only), max = 9000 + 1×3000 = 12000; a 12000 Digimon is
    // deletable, but this proves the base-9000 term via a 9000 target too.
    #[test]
    fn main_base_threshold_deletes_9000() {
        let reg = Registry::new(vec![&CARD, &MUSK_A, &OPP9K, &OPP12K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MUSKA"])); // 1 distinct-named [3M] → threshold 12000
        g.players[0].hand = vec!["EX7-066".into()];
        g.players[1].battle.push(inst(20, &["T-OPP9K"])); // 9000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 9000 Digimon was deleted"
        );
    }

    #[test]
    fn main_places_only_after_the_delete_has_resolved() {
        let reg = Registry::new(vec![&CARD, &MUSK_A, &OPP9K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-MUSKA"]));
        g.players[0].hand = vec!["EX7-066".into()];
        g.players[1].battle.push(inst(20, &["T-OPP9K"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(MAIN_DELETE_PICK.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(PLACE_HOST_PICK.text())
        );
        assert!(e.game().players[1].battle.iter().all(|i| i.iid != 20));
        assert!(e.game().players[1].trash.iter().any(|c| c == "T-OPP9K"));
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
    }

    // [Security]: delete 1 opponent Digimon with 12000 DP or less.
    #[test]
    fn security_deletes_le_12000() {
        let reg = Registry::new(vec![&CARD, &OPP12K]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP12K"])); // attacker + the ≤12000 delete target
        g.players[0].security = vec!["EX7-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "[Security] deleted the ≤12000 opponent Digimon"
        );
    }
}
