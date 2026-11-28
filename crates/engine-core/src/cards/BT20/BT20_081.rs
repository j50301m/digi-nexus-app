//! BT20-081 Fenriloogamon: Takemikazuchi ACE（フェンリルガモン：建御雷神ACE） — digimon / purple·yellow / Lv.7 / DP 16000 / play 9 / Mega / Virus / [Dark Animal]·[X Antibody]·[SoC]·[SEEKERS].
//! Digivolve: colors purple·yellow; cost 6; level 6.
//! Effect: [特殊進化] 〔ジョグレス〕「フェンリルガモン」+「パルスモン」の記述がある黄のLv.6:コスト0
//! [手札]【カウンター】≪ブラストジョグレス《「フェンリルガモン」+「カヅチモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）【登場時】【進化時】ターン終了まで、相手のデジモン2体をDP-10000。その後、このデジモンの進化元にテイマーカードがあるなら、DP10000以下の相手のデジモン1体を消滅させる。【アタック時】自分のセキュリティを上から1枚破棄することで、このデジモンの【進化時】効果1つを発揮する。
//! [特別ルール] ≪オーバーフロー《-5》≫（エリアかカードの下から、それ以外の場所に送られる場合、メモリー-5）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_081::ATK_GATE;
use crate::decision::prompt::catalog::bt20_081::BLAST_DNA_PROMPT;
use crate::decision::prompt::catalog::bt20_081::BLAST_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_081::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_081::DP_PICK_1;
use crate::decision::prompt::catalog::bt20_081::DP_PICK_2;

/// Blast DNA uses either named material on the field and its partner in hand.
fn is_blast_source(ctx: &Ctx, source: DnaSource) -> bool {
    ctx.blast_dna_material_available(source, &CARD)
}

fn hand_counter_blast_dna(ctx: &ActivationCtx) -> RunResult {
    // Either designated name may occupy the field slot; the shared DNA matcher checks the pair.
    let field_cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| is_blast_source(ctx, DnaSource::Field(iid.clone())))
        .collect();
    let hand_cands: Vec<CardId> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_source(ctx, DnaSource::Hand(*index)))
        .map(|(_, card)| card.clone())
        .collect();
    if field_cands.is_empty() || hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Optional Counter: gate, then each source pick.
    ctx.activate_selection(&BLAST_DNA_PROMPT, |ctx| {
        // ONE window: the ACE (a preselected sole-option target — this card in hand) + the field
        // [Fenriloogamon] (left slot) + the hand [Kazuchimon] (right slot, a zone material).
        let Some(ace_pos) = ctx.activating_hand_idx() else {
            return Ok(Outcome::Nothing);
        };
        let hand_slot: Vec<DnaSourceCand> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(index, _)| is_blast_source(ctx, DnaSource::Hand(*index)))
            .map(|(i, c)| DnaSourceCand::Zone {
                zone: CardZone::Hand,
                index: i,
                card: c.clone(),
            })
            .collect();
        let Some(choice) = ctx.pick_dna_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: vec![(ace_pos, CARD.number.to_string())],
            },
            DnaSourceSlots::Slots {
                slots: [
                    field_cands.into_iter().map(DnaSourceCand::Field).collect(),
                    hand_slot,
                ],
                headings: [
                    crate::cards::common::GROUP_BLAST_DNA_FIELD.clone(),
                    crate::cards::common::GROUP_BLAST_DNA_HAND.clone(),
                ],
            },
            Some(&|_, field, hand| ctx.blast_dna_set_available(ace_pos, field, hand)),
            &BLAST_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let [
            DnaPickedSource::Field(field_source),
            DnaPickedSource::Zone {
                zone: CardZone::Hand,
                index,
            },
        ] = choice.sources
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDnaDigivolve {
            hand_index: choice.target_idx,
            field_source,
            hand_source: index,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Whether a Tamer card is among `iid`'s digivolution cards (strictly below the active top).
fn has_tamer_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
    })
}

/// `[On Play]`/`[When Digivolving]`: -10000 DP to 2 DISTINCT opponent Digimon, then (if a Tamer is in
/// this Digimon's dvc) delete 1 opponent Digimon at ≤10000 DP after the debuffs resolve.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // -10000 DP to up to 2 DISTINCT opponent Digimon (Q4406 — the 2nd pick excludes the 1st). Each is a
    // mandatory pick when a target exists.
    let first = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK_1)?;
    let mut debuffed: Vec<Iid> = Vec::new();
    if let Some(t1) = first {
        debuffed.push(t1.clone());
        ops.push(Op::ModifyDp {
            iid: t1,
            delta: -10000,
            duration: Duration::ThisTurn,
        });
    }
    if let Some(t2) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().exclude(debuffed.first().cloned()),
        false,
        &DP_PICK_2,
    )? {
        debuffed.push(t2.clone());
        ops.push(Op::ModifyDp {
            iid: t2,
            delta: -10000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        delete_after_debuff(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            delete_after_debuff(ctx)
        }))
    }
}

fn delete_after_debuff(ctx: &Ctx) -> RunResult {
    if !ctx
        .self_iid
        .clone()
        .clone()
        .is_some_and(|me| has_tamer_under(ctx, me))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[When Attacking]`: §15-7 "by trashing your top security card" → re-activate 1 of this Digimon's
/// [When Digivolving] effects.
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATK_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
                target_iid: me,
                invocation: EffectInvocation {
                    as_this_effect: None,

                    all_boxes: false,
                    under_card: None,
                    optional: false,
                },
                when: When::WhenDigivolving,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT20-081",
    name: "フェンリルガモン：建御雷神ACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        // DUAL = two single-colour OR lines: PURPLE/YELLOW Lv.6 cost 6.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] [Fenriloogamon] + yellow Lv.6 w/[Pulsemon] in text: Cost 0. Left = the
    // exact [Fenriloogamon] name (no printed colour/level, §2-3-1-2 via `dna_card_reqs`,);
    // Right: yellow Lv.6 with [Pulsemon] in its text (Q4405).
    blast_dna: Some(["フェンリルガモン", "カヅチモン"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: None,
        },
        right: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(6),
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Is("フェンリルガモン")),
        Some(DnaCardReq::InText(TextToken::Pulsemon)),
    ]],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
        crate::TypeTrait::SEEKERS,
    ],
    also_named: &["フェンリルガモン：建御雷神"],
    properties: &[Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast DNA Digivolve ([Fenriloogamon] + [Kazuchimon])＞",
                "[手札]【カウンター】≪ブラストジョグレス《「フェンリルガモン」+「カヅチモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「芬里爾狼獸」+「建御雷獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“芬里尔魔狼兽”+“建御雷兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 2 of your opponent's Digimon get -10000 DP for the turn. Then, if a Tamer card is in this Digimon's digivolution cards, delete 1 of your opponent's 10000 DP or lower Digimon.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン2体をDP-10000。その後、このデジモンの進化元にテイマーカードがあるなら、DP10000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】在回合結束前，對方2隻數碼寶貝的DP值-10000。之後，若此數碼寶貝的進化元中有馴獸師卡，消滅對方1隻DP值10000以下的數碼寶貝。",
                "【登场时】【进化时】直到回合结束为止，对方2只数码宝贝的DP-10000。此后，若此数码宝贝的进化源中存在驯兽师卡牌，则消灭对方1只DP不高于10000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing your top security card, activate 1 of this Digimon's [When Digivolving] effects.",
                "【アタック時】自分のセキュリティを上から1枚破棄することで、このデジモンの【進化時】効果1つを発揮する。",
                "【攻擊時】從我方安全區最上面廢除1張卡片，並發揮此數碼寶貝1項【進化時】效果。",
                "【攻击时】可丢弃我方安防区最上方的1张卡牌，并发动此数码宝贝的1个【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast_dna(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FENRI: CardDef = CardDef {
        number: "T-FEN",
        name: "フェンリルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static KAZUCHI: CardDef = CardDef {
        number: "BT17-040",
        name: "カヅチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_A: CardDef = CardDef {
        number: "T-OA",
        name: "OppA",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_B: CardDef = CardDef {
        number: "T-OB",
        name: "OppB",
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

    #[test]
    fn dual_lines_dna_req_overflow_and_alias() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.properties.contains(&Property::Overflow(5)),
            "＜Overflow (-5)＞"
        );
        assert!(
            !CARD.properties.contains(&Property::BlastDigivolve),
            "Blast DNA does not print the ordinary Blast Digivolve keyword"
        );
        assert_eq!(CARD.dna.len(), 1, "one DNA req");
        assert_eq!(
            CARD.dna[0].right.color,
            Some(Color::Yellow),
            "the Pulsemon-text slot is yellow Lv.6"
        );
        // The [Fenriloogamon] slot is the exact name — no colour/level printed.
        assert!(CARD.dna[0].left.color.is_none() && CARD.dna[0].left.level.is_none());
        assert_eq!(
            CARD.dna_card_reqs,
            &[[
                Some(DnaCardReq::Is("フェンリルガモン")),
                Some(DnaCardReq::InText(TextToken::Pulsemon))
            ]]
        );
        assert!(
            crate::test_name_is(&CARD, "フェンリルガモン：建御雷神"),
            "ACE alias"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody canonical hyphen"
        );
    }

    // Regression: the STANDARD DNA path requires the exact [Fenriloogamon] name on the
    // left slot — a wrong-named Lv.6 + yellow Lv.6 pair (the old bare-Lv.6 left's accepted shape)
    // is rejected, another [Fenriloogamon: Takemikazuchi] does NOT fill the side (contains ≠
    // exact), and [Fenriloogamon] + yellow Lv.6 fuses in EITHER §8-2-2 order. Revert `dna_card_reqs`
    // to `&[]` (left back to bare Lv.6) → the wrong-named pair fuses; revert `Is` to `Contains` →
    // the Takemikazuchi fills the side → this fails.
    #[test]
    fn standard_dna_requires_the_exact_fenriloogamon_name() {
        static TAKEMI: CardDef = CardDef {
            number: "T-TAKE",
            name: "フェンリルガモン：建御雷神",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(16000),
            play_cost: CardNumber::new(16),
            ..CardDef::EMPTY
        };
        static ANON6: CardDef = CardDef {
            number: "T-A6",
            name: "Anon6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        fn base(reg_seed: &'static str) -> Game {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].hand = vec!["BT20-081".into()];
            g.players[0].deck = vec![reg_seed.into(); 3];
            g
        }
        let reg = Registry::new(vec![&CARD, &FENRI, &KAZUCHI, &TAKEMI, &ANON6]);
        // Negative 1: a wrong-named Lv.6 + the yellow Lv.6 Kazuchimon.
        let mut g = base("BT17-040");
        g.players[0].battle.push(inst(1, &["T-A6"]));
        g.players[0].battle.push(inst(2, &["BT17-040"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT20-081".to_string()),
            "a wrong-named Lv.6 no longer fills the [Fenriloogamon] slot (r={r:?})"
        );
        // Negative 2 (exact vs contains): a [Fenriloogamon: Takemikazuchi] does not fill it.
        let mut g2 = base("BT17-040");
        g2.players[0].battle.push(inst(1, &["T-TAKE"]));
        g2.players[0].battle.push(inst(2, &["BT17-040"]));
        let mut e2 = Engine::new(g2, &reg);
        let r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e2.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT20-081".to_string()),
            "[Fenriloogamon: Takemikazuchi] does not fill the exact [Fenriloogamon] slot (r={r2:?})"
        );
        // Positive + §8-2-2 either-order: Kazuchimon (yellow Lv.6) listed FIRST, the (red!)
        // Fenriloogamon second — the left slot carries no colour/level, only the exact name.
        let mut g3 = base("BT17-040");
        g3.players[0].battle.push(inst(1, &["BT17-040"]));
        g3.players[0].battle.push(inst(2, &["T-FEN"]));
        let mut e3 = Engine::new(g3, &reg);
        let mut r3 = e3.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r3 == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r3 = match e3.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e3.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e3.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e3.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e3.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-081")),
            "[Kazuchimon]+[Fenriloogamon] fuses in the swapped §8-2-2 order"
        );
    }

    // {Hand}[Counter] ＜Blast DNA Digivolve＞: fuse a field [Fenriloogamon] + a hand [Kazuchimon] into
    // Takemikazuchi (a DNA digivolve), then the [When Digivolving] gives -10000 to 2 opponents.
    #[test]
    fn blast_dna_fuses_and_debuffs_two_opponents() {
        let reg = Registry::new(vec![&CARD, &FENRI, &KAZUCHI, &OPP_A, &OPP_B]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FEN"])); // field Fenriloogamon (Lv.6)
        g.players[0].hand = vec!["BT20-081".into(), "BT17-040".into()];
        g.players[1].battle.push(inst(10, &["T-OA"])); // 11000
        g.players[1].battle.push(inst(11, &["T-OB"])); // 9000
        g.players[1].battle.push(inst(12, &["T-OA"])); // the attacker (opens the counter)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 12,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        let mut first_dp_pick = true;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let d = e.decision().expect("d");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one Blast window: the ACE target + the field Fenriloogamon + the hand
                // Kazuchimon.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "BT20-081",
                    &["T-FEN", "BT17-040"],
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The two DP picks = opponents 10/11.
                    if first_dp_pick {
                        first_dp_pick = false;
                    }
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-081")),
            "blast-DNA fused into Takemikazuchi"
        );
        // Both opponents got -10000 (11000→1000, 9000→ -1000 → would be 0-floored at read time).
        assert!(
            crate::effective_dp(c, &reg, 10) <= 1000,
            "opponent A got -10000 DP"
        );
        assert!(
            crate::effective_dp(c, &reg, 11) <= 0,
            "opponent B got -10000 DP"
        );
    }

    // [When Digivolving] WITH a Tamer in dvc: after -10000 to a 11000-DP opponent (→1000), delete a
    // ≤10000 opponent (the debuffed one is now ≤10000 and a legal delete target).
    #[test]
    fn tamer_in_dvc_enables_le10000_delete() {
        let reg = Registry::new(vec![&CARD, &KAZUCHI, &TAMER, &OPP_A, &OPP_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        // A Lv.6 yellow source with a Tamer already in its dvc → after digivolving into Takemikazuchi
        // the Tamer is still among the dvc.
        g.players[0].battle.push(inst(1, &["T-TAM", "BT17-040"])); // Tamer (bottom dvc) + Kazuchimon top
        g.players[0].hand = vec!["BT20-081".into()];
        g.players[0].deck = vec!["BT17-040".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OA"])); // 11000 → after -10000 = 1000 (deletable)
        g.players[1].battle.push(inst(11, &["T-OB"])); // 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut dp_picks = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_delete = d.prompt.label.as_ref() == Some(&DELETE_PICK);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_delete {
                        assert_eq!(options, vec![10, 11]);
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 1000);
                        assert!(crate::effective_dp(e.game(), &reg, 11) <= 0);
                        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 11));
                        assert!(e.game().players[1].trash.is_empty());
                        e.answer_choice(Answer::Iids(vec![10])) // delete the debuffed 11000→1000
                    } else {
                        dp_picks += 1;
                        // -10000 picks: target 10 first, then 11.
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(dp_picks >= 1, "the -10000 DP picks were offered");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤10000 opponent was deleted"
        );
    }

    // box #1 [On Play]: -10000 DP to 2 distinct opponent Digimon, via a real (non-digivolve) play.
    #[test]
    fn on_play_debuffs_two_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_A, &OPP_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-081".into()];
        g.players[1].battle.push(inst(10, &["T-OA"])); // 11000
        g.players[1].battle.push(inst(11, &["T-OB"])); // 9000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            crate::effective_dp(c, &reg, 10) <= 1000,
            "opponent A got -10000 DP"
        );
        assert!(
            crate::effective_dp(c, &reg, 11) <= 0,
            "opponent B got -10000 DP"
        );
    }

    // box #3 [When Attacking]: by trashing the top security card, re-activate 1 of this Digimon's
    // [When Digivolving] effects (the -10000-to-2-opponents box).
    #[test]
    fn when_attacking_trashes_security_to_reactivate_digivolving() {
        let reg = Registry::new(vec![&CARD, &OPP_A, &OPP_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-081"])); // the attacker
        g.players[0].security = vec![SecCard::down("T-OA".into())];
        g.players[1].battle.push(inst(10, &["T-OA"])); // 11000
        g.players[1].battle.push(inst(11, &["T-OB"])); // 9000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Bool(true),     // the [When Attacking] gate
                Answer::Iids(vec![10]), // -10000 DP pick #1
                Answer::Iids(vec![11]), // -10000 DP pick #2
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed as the cost"
        );
        assert!(
            crate::effective_dp(c, &reg, 11) <= 0,
            "the re-activated [When Digivolving] gave -10000 to opponent B"
        );
    }
}
