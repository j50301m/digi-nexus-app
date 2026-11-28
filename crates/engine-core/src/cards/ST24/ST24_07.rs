//! ST24-07 ShineGreymon（シャイングレイモン） — digimon / yellow·red / Lv.6 / DP 12000 / play — / Mega / Vaccine / [Light Dragon]·[DATA SQUAD].
//! Digivolve: colors yellow·red; cost 4; level 5.
//! Effect: [特殊進化] 〔進化〕名称に「ライズグレイモン」を含むLv.5/特徴「セイバーズ」を持つLv.5:コスト3
//! ≪突進≫≪貫通≫≪Sアタック+1≫【進化時】【アタック時】[ターン1回]自分の手札/トラッシュから、登場コスト5以下のテイマーカード1枚をコストを支払わず登場できる。その後、ターン終了まで、相手のデジモン1体をDP-9000。
//! [デュアル効果] ≪使用条件《特徴「セイバーズ」》≫（指定のカードで色条件を無視できる）【メイン】ターン終了まで、相手のデジモン1体をDP-6000。その後、DP7000以下の相手のデジモン1体を消滅させる。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_07::DEBUFF_PICK;
use crate::decision::prompt::catalog::st24_07::DELETE_PICK;
use crate::decision::prompt::catalog::st24_07::DUAL_DEBUFF_PICK;

/// "1 Tamer card with a play cost of 5 or less" — the free-play filter.
fn tamer_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.is_play_cost_at_most(5)
}

// Digimon-side box — `[When Digivolving] [When Attacking] [Once Per Turn]`: the gated free
// Tamer ≤5 play (hand ∪ trash), then the INDEPENDENT mandatory −9000.
fn play_tamer_then_debuff(ctx: &Ctx) -> RunResult {
    if let Some(op) = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], tamer_le5)? {
        return Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            debuff_after_play(ctx)
        }));
    }
    debuff_after_play(ctx)
}

fn debuff_after_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // ja 「その後、…DP-9000。」 — a separate sentence, NOT a 「〜することで」 cost: the
    // debuff is mandatory and runs whether or not the Tamer play happened.
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: t,
            delta: -9000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

// DUAL Option side `[Main]` — mandatory −6000, then delete 1 opponent Digimon with 7000 DP
// or less, read on the post-debuff board.
fn debuff_then_delete_le7000(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DUAL_DEBUFF_PICK)?
    else {
        // No opponent Digimon to debuff: the delete is judged on the board as it stands.
        return then_delete_le7000(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: t,
            delta: -6000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _applied| then_delete_le7000(ctx),
    ))
}

/// "Then, delete 1 of your opponent's Digimon with 7000 DP or less." — the DP comparison is taken
/// on the board AFTER the −6000 landed (§15-8-3-7), so a debuff the target was immune to does not
/// bring it into range.
fn then_delete_le7000(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    data_squad(card, &crate::card_query::catalog::st24_07::TRAIT_EXACT_1)
}

pub static CARD: CardDef = CardDef {
    number: "ST24-07",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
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
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // "Lv.5 w/[RizeGreymon] in name or w/[DATA SQUAD] trait: Cost 3" — the OR needs two
        // lines (`digivolve_line_ok` ANDs `name` and `traits` within one line).
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ライズグレイモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON, crate::TypeTrait::DATA_SQUAD],
    properties: &[
        Property::Raid,
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::ArtsDigivolve,
    ],
    dual: Some(DualSide {
        name: "ジオグレイソード",
        colors: &[Color::Yellow, Color::Red],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| debuff_then_delete_le7000(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, delete 1 of your opponent's Digimon with 7000 DP or less.",
                "【メイン】ターン終了まで、相手のデジモン1体をDP-6000。その後、DP7000以下の相手のデジモン1体を消滅させる。",
                "【主要】在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，消滅對方1隻DP值7000以下的數碼寶貝。",
                "【主要】直到回合结束为止，对方的1只数码宝贝DP-6000。此后，消灭对方1只DP不高于7000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 Tamer card with a play cost of 5 or less from your hand or trash without paying the cost. Then, 1 of your opponent's Digimon gets -9000 DP for the turn.",
                "【進化時】【アタック時】[ターン1回]自分の手札/トラッシュから、登場コスト5以下のテイマーカード1枚をコストを支払わず登場できる。その後、ターン終了まで、相手のデジモン1体をDP-9000。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，1張登場消耗值5以下的馴獸師卡不需耗費消耗值即可登場。之後，在回合結束前，對方1隻數碼寶貝的DP值-9000。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌/废弃区中，不支付费用登场1张登场费用不高于5的驯兽师卡牌。此后，直到回合结束为止，对方1只数码宝贝的DP-9000。\n选项：大地暴龙剑\n《使用条件《特征“拯救队”》》（我方存在指定的卡牌也可以无视颜色条件）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolvingOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| play_tamer_then_debuff(ctx),
        },
    )],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A GREEN Lv.5 whose name CONTAINS "RizeGreymon" (no trait): matches ONLY the name line.
    static RIZE5: CardDef = CardDef {
        number: "T-RZ5",
        name: "ライズグレイモン Custom",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A GREEN Lv.5 with the [DATA SQUAD] trait (no name match): matches ONLY the trait line.
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "Squadmon Prime",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A Tamer with play cost 5 — INSIDE the free-play filter.
    static T5: CardDef = CardDef {
        number: "T-TM5",
        name: "Fivetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Tamer with play cost 6 — OUTSIDE the filter (never offered).
    static T6: CardDef = CardDef {
        number: "T-TM6",
        name: "Sixtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A red [DATA SQUAD] Tamer — the ＜Use Req.＞ waiver source that satisfies no digivolve
    // line (so the post-use ＜Arts Digivolve＞ pick never appears in the DUAL tests).
    static DST: CardDef = CardDef {
        number: "T-DST",
        name: "Squadtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    // Opponent Digimon: 12000 (deletable only after the −6000) and 8000 (never ≤7000 here).
    static FOE12: CardDef = CardDef {
        number: "T-F12",
        name: "Foemon 12000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE8: CardDef = CardDef {
        number: "T-F8",
        name: "Foemon 8000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &RIZE5, &DS5, &T5, &T6, &DST, &YEL, &RED, &FOE12, &FOE8, &FILL,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // The OR special line, both halves: a name-CONTAINS Lv.5 digivolves for 3, and a
    // trait-only Lv.5 digivolves for 3 (a GREEN source matches neither standard line).
    #[test]
    fn special_line_or_accepts_name_or_trait_at_cost_3() {
        let reg = registry();
        for src in ["T-RZ5", "T-DS5"] {
            let mut g = base_game();
            g.players[0].battle.push(inst(1, &[src]));
            g.players[0].hand = vec!["ST24-07".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(g, &reg);
            // No Tamer candidate and no opponent Digimon → the whole box skips silently.
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
                StepResult::Idle,
                "src {src}"
            );
            assert_eq!(e.committed().memory, 10 - 3, "src {src} pays the OR line");
        }
    }

    // [When Digivolving]: the gated Tamer ≤5 play lands from the TRASH for free (the cost-6
    // Tamer is filtered out), then the mandatory −9000 hits the picked opponent Digimon.
    #[test]
    fn box_plays_tamer_from_trash_then_debuffs() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RZ5"]));
        g.players[0].hand = vec!["ST24-07".into()];
        g.players[0].trash = vec!["T-TM5".into(), "T-TM6".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-F12"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(GATED_PLAY_PICK_PROMPT.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["T-TM5".to_string()], "cost-6 filtered out");
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DEBUFF_PICK.text().clone())
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == ["T-TM5"])
        );
        assert!(!e.game().players[0].trash.iter().any(|c| c == "T-TM5"));
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "only the digivolve line was paid");
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-TM5"]),
            "the Tamer was played for free from the trash"
        );
        assert_eq!(crate::effective_dp(c, &reg, 5), 12000 - 9000);
    }

    // ja 「その後」 independence: declining the Tamer play still asks the mandatory −9000.
    #[test]
    fn debuff_is_independent_of_the_declined_play() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RZ5"]));
        g.players[0].hand = vec!["ST24-07".into()];
        g.players[0].trash = vec!["T-TM5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(5, &["T-F12"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-TM5".to_string()),
            "not played"
        );
        assert_eq!(crate::effective_dp(c, &reg, 5), 12000 - 9000, "still −9000");
    }

    // §4-6-2: the printed card reads `Can't play to the field.` above its cost circle (verified on
    // its own image), and the two ways to use a DUAL card are digivolving with the Digimon
    // information or using the Option information. The engine used to hard-play it for the printed
    // cost, and this test asserted that it did.
    #[test]
    fn the_dual_digimon_side_cannot_be_played_to_the_field() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST24-07".into()];
        g.players[0].trash = vec!["T-TM5".into()];
        g.players[1].battle.push(inst(5, &["T-F12"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no gate, no debuff pick — and no play"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["ST24-07".to_string()]);
        assert_eq!(c.memory, before, "and nothing was paid");
        assert_eq!(crate::effective_dp(c, &reg, 5), 12000, "no −9000");
    }

    // The DUAL Option side (use cost 5) + C-2: a 12000-DP Digimon debuffed to 6000 IS a
    // legal ≤7000 delete target, while an untouched 8000 is not — the delete pool is judged
    // post-debuff.
    #[test]
    fn dual_use_debuffs_then_deletes_with_post_buff_dp() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DST"])); // ＜Use Req.＞ waiver source
        g.players[0].hand = vec!["ST24-07".into()];
        g.players[1].battle = vec![inst(5, &["T-F12"]), inst(6, &["T-F8"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(DUAL_DEBUFF_PICK.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        // C-2: 12000 − 6000 = 6000 ≤ 7000 → deletable; 8000 > 7000 → not offered.
        match e.decision().expect("delete pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![5], "only the just-debuffed one is ≤7000");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the Option side pays use_cost 5");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the debuffed Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "8000 survives"
        );
        assert_eq!(c.players[0].trash, vec!["ST24-07".to_string()], "§9-1-5");
    }

    // ＜Use Req.＞ / §4-22: the yellow×red DUAL needs BOTH colours on your field to be used —
    // unless a [DATA SQUAD] card waives the requirement entirely.
    #[test]
    fn use_requires_data_squad_waiver_or_both_colours() {
        let reg = registry();
        let usable = |field: &[&str]| {
            let mut g = base_game();
            for (k, &c) in field.iter().enumerate() {
                g.players[0].battle.push(inst(10 + k as crate::Iid, &[c]));
            }
            g.players[0].hand = vec!["ST24-07".into()];
            legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| {
                    matches!(
                        a,
                        Action::UseOption {
                            player: 0,
                            hand_idx: 0,
                        }
                    )
                })
        };
        assert!(!usable(&["T-YEL"]), "yellow alone fails §4-22");
        assert!(usable(&["T-YEL", "T-RED"]), "both colours present → usable");
        assert!(
            usable(&["T-DST"]),
            "＜Use Req. ([DATA SQUAD] trait)＞ waives the colour requirement"
        );
    }

    // ＜Arts Digivolve＞ (§4-20): after the use, instead of the trash, a [DATA SQUAD] Lv.5
    // field card digivolves into this card for free — and the A7 box fires off the arts
    // digivolve (the mandatory −9000 lands).
    #[test]
    fn arts_digivolve_overwrites_the_trash_and_fires_the_box() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DS5"])); // waiver source AND arts target
        g.players[0].hand = vec!["ST24-07".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(5, &["T-F12"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // [Main]: −6000 pick (forced) → no ≤7000 target (12000−6000=6000 only if picked;
        // pick 5 → it becomes deletable). To isolate the arts path, delete it.
        let mut saw_arts = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DEBUFF_PICK) =>
                {
                    assert_eq!(options, vec![5]);
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DUAL_DEBUFF_PICK)
                        || label.as_ref() == Some(&DELETE_PICK) =>
                {
                    let _ = options;
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                // The optional §18-2-2 arts-source pick (iid 1 is the only candidate).
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![1]);
                    saw_arts = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_arts, "the arts-source pick was offered");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-DS5".to_string(), "ST24-07".to_string()],
            "the arts digivolve stacked the used card on top for free"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST24-07".to_string()),
            "§4-20 overwrote the §9-1-5 trash"
        );
        assert_eq!(c.memory, 10 - 5, "the use cost 5 was still paid");
    }
}
