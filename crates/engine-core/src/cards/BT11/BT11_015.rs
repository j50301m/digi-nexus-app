//! BT11-015 OmniShoutmon（オメガシャウトモン） — digimon / red / Lv.5 / DP 8000 / play 8 / Ultimate / Data / [Dragonkin]·[Xros Heart].
//! Digivolve: colors red·blue; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕「シャウトモン」から4
//! 自分がデジクロスするとき、このカード/デジモンの名称は「シャウトモン」としても扱う。【進化時】DP4000以下の相手のデジモン1体を消滅させる。このデジモンの進化元に「シャウトモン」があるとき、代わりにDP4000以下の相手のデジモン2体を消滅させる。【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）
//! Inherited: 【自分のターン】このデジモンが名称に「シャウトモン」を含む間、このデジモンは≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）を得る。
//! Security: (none)

use crate::card_query::catalog::bt11_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_015::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_015::DELETE_PICK_TWO;

/// "[Shoutmon] is in this Digimon's digivolution cards" — §2-3-1-2, the card named exactly
/// [Shoutmon]; the inherited box below is the §2-3-1-3 containment read.
fn shoutmon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .map(|(_, d)| d)
            .any(|d| query::NAME_EXACT_SHOUTMON.matches(&d))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if shoutmon_under(ctx, me) {
        // "delete 2 … instead" — up to 2, mandatory-as-available.
        let cands = ctx.all_digimons(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        );
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let n = cands.len().min(2) as u8;
        let chosen = ctx.pick_digimons_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            n,
            n,
            &DELETE_PICK_TWO,
        )?;
        Ok(Outcome::Sequence(
            Simultaneous::Delete { targets: chosen }.into_ops(),
        ))
    } else {
        // "delete 1 …" — mandatory when a target exists.
        let Some(victim) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
    }
}

/// inherited `[Your Turn]` ＜Security Attack +1＞ while the carrier's name contains [Shoutmon].
fn inherited_secatk_while_shoutmon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_SHOUTMON))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-015",
    prints_save: true,
    name: "オメガシャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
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
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 4 from [Shoutmon] — colour-agnostic, any level.
        DigivolveReq {
            colors: &[],
            cost: 4,
            name_exact: Some("シャウトモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::XROS_HEART],
    // Scoped to DigiXros by the printed rule — see the header.
    xros_also_named: &["シャウトモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If [Shoutmon] is in this Digimon's digivolution cards, delete 2 of your opponent's Digimon with 4000 DP or less instead.",
                "【進化時】DP4000以下の相手のデジモン1体を消滅させる。このデジモンの進化元に「シャウトモン」があるとき、代わりにDP4000以下の相手のデジモン2体を消滅させる。",
                "【進化時】消滅對方1隻DP值4000以下的數碼寶貝。此數碼寶貝的進化元中有「咆哮獸」時，則消滅對方2隻DP值4000以下的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于4000的数码宝贝。当此数码宝贝的进化源中存在“高吼兽”时，则效果改为消灭对方2只DP不高于4000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::XrosAlias(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would DigiXros, the name of this card/Digimon is also treated as [Shoutmon].",
                "自分がデジクロスするとき、このカード/デジモンの名称は「シャウトモン」としても扱う。",
                "我方進行數碼合體時，此卡片/數碼寶貝的名稱也可視為「咆哮獸」。",
                "当我方将要数码合体时，此卡牌/数码宝贝的名称也视为“高吼兽”。",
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
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_secatk_while_shoutmon_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUTMON: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// The printed rule scopes the [Shoutmon] alias to "when you would DigiXros", so it
    /// rides `xros_also_named` and is invisible to every other name read. The engine-level halves
    /// come first: a DigiXros slot naming [Shoutmon] still takes this card, while this card's OWN
    /// `[Digivolve] 4 from [Shoutmon]` line no longer accepts a second copy of itself.
    #[test]
    fn shoutmon_alias_applies_only_to_digixros() {
        /// A host whose only material slot is "[Shoutmon] ×1" — the §7-2 read of the alias.
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH394",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["シャウトモン"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XROS_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-015"]));
        g.players[0].hand = vec!["T-XH394".into(), "BT11-015".into()];
        g.players[0].deck = vec!["BT11-015".into(), "BT11-015".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            // NOT discriminating on its own: a slot's name read is CONTAINS, and the printed
            // 「オメガシャウトモン」 already contains 「シャウトモン」, so this passes with or without
            // the alias.
            // (BT19-035/BT21-027 carry the discriminating version — their printed names do not
            // contain their aliases.) Kept as the statement of the requirement; the half that bites
            // here is the digivolve line below.
            "a §7-2 [Shoutmon] material slot still accepts this card (Q3089)"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 1,
                target: 1,
            }),
            "outside DigiXros this card is [OmniShoutmon] only, so it cannot be its own \
             `4 from [Shoutmon]` source"
        );
        // …and the alias really is invisible to the general name read.
        assert!(!crate::test_name_is(&CARD, "シャウトモン"));
        assert!(
            crate::test_name_is(&CARD, "オメガシャウトモン"),
            "printed name"
        );
        assert!(
            crate::test_name_contains(&CARD, "シャウトモン"),
            "the printed name still CONTAINS it (§2-3-1-3)"
        );
    }

    // [When Digivolving] over a [Shoutmon] source → [Shoutmon] is in the digivolution cards → delete 2.
    #[test]
    fn when_digivolving_over_shoutmon_deletes_two() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        // A Shoutmon to digivolve OmniShoutmon onto (the [Digivolve] 4 from [Shoutmon] line).
        g.players[0].battle.push(inst(1, &["T-SH"]));
        g.players[0].hand = vec!["BT11-015".into()];
        g.players[0].deck = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // A Shoutmon (Red Lv.4) matches TWO distinct digivolve costs — the Red Lv.4 line
                // (cost 3) and the "[Digivolve] 4 from [Shoutmon]" line (cost 4) — so the engine
                // asks which line/cost to use (§8-1-2-1). Either way [Shoutmon] ends up under, so
                // pick the cheapest (index 0).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick: Vec<crate::Iid> = options.into_iter().take(2).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle.len(),
            0,
            "[Shoutmon] under → deleted 2"
        );
    }

    // [When Digivolving] over a non-Shoutmon source → delete only 1.
    #[test]
    fn when_digivolving_without_shoutmon_deletes_one() {
        let reg = Registry::new(vec![&CARD, &RED4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R4"])); // Red Lv.4, no [Shoutmon]
        g.players[0].hand = vec!["BT11-015".into()];
        g.players[0].deck = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle.len(),
            1,
            "no [Shoutmon] under → deleted only 1"
        );
    }

    // [On Deletion] ＜Save＞: place this card under a chosen own Tamer.
    #[test]
    fn on_deletion_save() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-015"]));
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT11-015"),
            "saved under the Tamer"
        );
    }

    // inherited [Your Turn] ＜Security Attack +1＞ while the carrier's name has [Shoutmon].
    #[test]
    fn inherited_secatk_while_shoutmon() {
        // Bury OmniShoutmon under a [Shoutmon]-named top (it is itself [Shoutmon] via name).
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &RED4]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT11-015", "T-SH"])); // Shoutmon top → [Shoutmon] in name
        g.players[0].battle.push(inst(2, &["BT11-015", "T-R4"])); // Red4mon top → no [Shoutmon]
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Shoutmon] top → ＜SA+1＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "non-[Shoutmon] top → none"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Your Turn] only"
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. The printed line is Red/Blue Lv.4, so a GREEN Lv.3 source can only come in through
    /// `[Digivolve] 4 from [Shoutmon]`. Shoutmon X4 really ships (BT10-009) and really is a
    /// different card from [Shoutmon].
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "シャウトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "シャウトモンX4",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"]));
        g.players[0].battle.push(inst(2, &["T-CT"]));
        g.players[0].hand = vec!["BT11-015".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Shoutmon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[Shoutmon X4] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
