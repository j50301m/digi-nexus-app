//! BT9-102 Attack of the Heavy Mobile Digimon!（重機動デジモンの進撃！！） — Black Option, play cost 0.
//! Effect: [Main] You may trash 1 card with [Cyborg] or [Machine] in its traits in your hand to have
//!         all of your level 6 Digimon with [Machine] in their traits gain ＜Rush＞ (This Digimon can
//!         attack the turn it comes into play) and "[On Play] If this Digimon has a digivolution card,
//!         ＜Blitz＞. (This Digimon can attack when your opponent has 1 or more memory.)" for the turn.
//! Inherited: (none)
//! Security: [Security] You may trash 1 Digimon card with [Cyborg] or [Machine] in its traits in
//!         your hand to delete 1 of your opponent's Digimon whose play cost is less than or equal to
//!         the trashed card's play cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_102::MAIN_GATE;
use crate::decision::prompt::catalog::bt9_102::MAIN_TRASH_PICK;
use crate::decision::prompt::catalog::bt9_102::SEC_DELETE_PICK;
use crate::decision::prompt::catalog::bt9_102::SEC_GATE;
use crate::decision::prompt::catalog::bt9_102::SEC_TRASH_PICK;

/// "[Cyborg] or [Machine] in its traits" — the §A7 trait view.
fn cyborg_or_machine(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt9_102::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt9_102::TRAIT_EXACT_2.matches(&d)
}

static MAIN_ATTACK_HEAVY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| cyborg_or_machine(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &MAIN_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            Ok(Outcome::Sequence(vec![Op::AddTimedAura {
                suspended: None,
                recipient: None,
                controller: p,
                dp: 0,
                keyword: Some(Kw::Rush),
                requires_keyword: None,
                attack_unsuspended_scope: None,
                restriction: None,
                immunity: None,
                max_digivolution_cards: None,
                min_level: Some(6),
                max_level: Some(6),
                required_trait: Some("マシーン型".to_string()),
                effect: Some(("BT9-102".to_string(), 1)), // the granted [On Play] ＜Blitz＞ body
                side: AuraSide::Own,
                duration: Duration::ThisTurn,
            }]))
        }
    }),
});

/// Granted `[On Play]` body: if the holder has a digivolution card, grant SELF ＜Blitz＞ for the turn.
fn granted_on_play_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has a digivolution card" — its stack has ≥1 card UNDER the top.
    let has_dv = ctx
        .game
        .instance(&me)
        .map(|i| i.digivolution_len() >= 1)
        .unwrap_or(false);
    if !has_dv {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

static SECURITY_DELETE_BY_COST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SEC_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| d.printed_card_type() == CardType::Digimon && cyborg_or_machine(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &SEC_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let trashed_cost = input
            .paid()
            .and_then(|paid| paid.trashed_hand_cards(ctx.registry).next())
            .map_or(CardNumber::ABSENT, |d| d.play_cost());
        {
            // Delete 1 opponent Digimon with play cost ≤ the trashed card's play cost.
            // Ruling 57 (2), evidence B: a derived cap whose reference card has NO play cost
            // cannot establish the comparison, so nothing satisfies it.
            let cap = trashed_cost;
            if !cap.exists() {
                return Ok(Outcome::Nothing);
            };
            let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(cap),
                false,
                &SEC_DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    blitz_effects: &[1],
    number: "BT9-102",
    name: "重機動デジモンの進撃！！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(0),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may trash 1 card with [Cyborg] or [Machine] in its traits in your hand to have all of your level 6 Digimon with [Machine] in their traits gain ＜Rush＞ (This Digimon can attack the turn it comes into play) and “[On Play] If this Digimon has a digivolution card, ＜Blitz＞. (This Digimon can attack when your opponent has 1 or more memory.)” for the turn.",
                "【メイン】自分の手札から、特徴に「サイボーグ型」か「マシーン型」を持つカード1枚を破棄することで、このターンの間、特徴に「マシーン型」を持つLv.6の自分のデジモン全ては、≪速攻≫（このデジモンは登場したターンでもアタックできる）と「【登場時】このデジモンに進化元があるとき、≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）」の効果を得る。",
                "【主要】從我方手牌中，廢除1張擁有「生化型」或「機械型」特徴的數碼寶貝卡，在這個回合，我方擁有「機械型」特徵的Lv.6數碼寶貝全體獲得《速攻》（此數碼寶貝在登場回合即可攻擊）和「【登場時】此數碼寶貝有進化元時，《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）」的效果。",
                "【主要】可从我方手牌中丢弃1张拥有“改造型”或“机械型”特征的卡牌，本回合中，我方所有拥有“机械型”特征的Lv.6数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）和“【登场时】当此数码宝贝持有进化源时，《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）”的效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may trash 1 Digimon card with [Cyborg] or [Machine] in its traits in your hand to delete 1 of your opponent’s Digimon whose play cost is less than or equal to the trashed card’s play cost.",
                "【セキュリティ】自分の手札から、特徴に「サイボーグ型」か「マシーン型」を持つカード1枚を破棄することで、破棄したカードの登場コスト以下の相手のデジモン1体を消滅させる。",
                "【安全區】從我方手牌中，廢除1張擁有「生化型」或「機械型」特徴的數碼寶貝卡，並消滅對方1隻登場消耗值低於廢除卡片的數碼寶貝。",
                "【安防】可从我方的手牌中丢弃1张拥有“改造型”或“机械型”特征的卡牌，并消灭对方1只登场费用不高于被丢弃的卡牌的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If this Digimon has a digivolution card, ＜Blitz＞. (This Digimon can attack when your opponent has 1 or more memory.)",
                "【登場時】このデジモンに進化元があるとき、≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【登場時】此數碼寶貝有進化元時，《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【登场时】当此数码宝贝持有进化源时，《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_ATTACK_HEAVY_STAGES,
        }),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_play_blitz(ctx),
            },
        ),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &SECURITY_DELETE_BY_COST_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Machine]-trait Digimon — the [Main] grant target.
    static MACHINE6: CardDef = CardDef {
        number: "T-M6",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A [Cyborg] Digimon hand card (the cost; play cost 5).
    static CYBORG5: CardDef = CardDef {
        number: "T-CY5",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trashing a [Cyborg] card grants the current Lv.6 [Machine] Digimon ＜Rush＞ for the turn.
    #[test]
    fn main_grants_rush_to_current_lv6_machine() {
        let reg = Registry::new(vec![&CARD, &BLACK, &MACHINE6, &CYBORG5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-102".into(), "T-CY5".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"])); // §4-22 colour source
        // A Lv.6 [Machine] played THIS turn (summoning-sick) — Rush should let it attack.
        let mut m6 = inst(2, &["T-M6"]);
        m6.played_this_turn = true;
        m6.entered_turn = 3;
        g.players[0].battle.push(m6);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-CY5").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-CY5"),
            "the [Cyborg] card was trashed"
        );
        // ＜Rush＞ granted: the summoning-sick Lv.6 [Machine] can now attack.
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "the Lv.6 [Machine] gained ＜Rush＞ this turn"
        );
    }

    /// A Lv.6 [Machine] DigiXros card — the only play path that lands a FRESHLY PLAYED Digimon
    /// already holding digivolution cards, which is what the granted `[On Play]` body needs to see
    /// ("if this Digimon has a digivolution card, ＜Blitz＞").
    static XROS_M6: CardDef = CardDef {
        number: "T-XM6",
        name: "Xrosドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::MACHINE],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["Blackmon"]),
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 3,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    /// The Lv.5 twin of [`XROS_M6`]: a later entrant that lands WITH a digivolution card but is
    /// outside the level gate, so neither aura payload (keyword or granted `[On Play]`) reaches it.
    static XROS_M5: CardDef = CardDef {
        number: "T-XM5",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["Blackmon"]),
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 3,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    /// A Lv.7 [Machine] DigiXros — the reverse-direction `max_level` negative: INSIDE `min_level`
    /// (7 ≥ 6) but OUTSIDE `max_level` (7 > 6), which the pre-existing Lv.5 negative case can't
    /// exercise (Lv.5 already fails on `min_level` alone, so a broken/always-true `max_level` check
    /// would go unnoticed). Lands WITH a digivolution card, so the granted `[On Play]` body's own
    /// "has a digivolution card" condition is satisfied too — the only thing keeping it silent must
    /// be the `max_level` gate at BOTH read points (`collect_modifiers` for ＜Rush＞,
    /// `collect_timed_aura_responders` for the granted ＜Blitz＞ body).
    static XROS_M7: CardDef = CardDef {
        number: "T-XM7",
        name: "Xrosmon Seven",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::MACHINE],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["Blackmon"]),
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 3,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    /// A Lv.5 [Machine] and a Lv.6 NON-[Machine] — the two negative recipients of the aura gate.
    static MACHINE5: CardDef = CardDef {
        number: "T-M5",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static BEAST6: CardDef = CardDef {
        number: "T-B6",
        name: "Beastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };

    fn aura_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    /// Answer the `[Main]`: yes to the gate, then trash the [Cyborg] card.
    fn use_the_option(e: &mut Engine) {
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-CY5").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the [Main] resolved");
    }

    // Q1907: a Lv.6 [Machine] that enters AFTER the effect resolved gains ＜Rush＞ AND its
    // granted `[On Play]` body fires — here through a DigiXros, the play path that lands a fresh
    // Digimon already holding digivolution cards, so the granted body's "if this Digimon has a
    // digivolution card" is true and it grants itself ＜Blitz＞.
    #[test]
    fn q1907_later_entering_lv6_machine_gains_rush_and_the_granted_on_play_fires() {
        let reg = Registry::new(vec![&CARD, &BLACK, &CYBORG5, &XROS_M6]);
        let mut g = aura_game();
        // NOTE: no Lv.6 [Machine] on the board at all when the Option is used.
        g.players[0].hand = vec!["BT9-102".into(), "T-CY5".into(), "T-XM6".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"])); // §4-22 colour source + the Xros material
        let mut e = Engine::new(g, &reg);
        use_the_option(&mut e);
        assert_eq!(
            e.committed().timed_auras().len(),
            1,
            "the [Main] left a live board aura, not a per-iid snapshot"
        );
        // NOW play the Lv.6 [Machine] — a DigiXros over the Lv.3 already on the field.
        // BT9-102 and T-CY5 both left the hand, so the Xros card is the only card left in it.
        assert_eq!(e.committed().players[0].hand, vec!["T-XM6".to_string()]);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: Vec::new(),
        });
        let mut guard = 0;
        let mut r = r;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMaterials { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let xros = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-XM6"))
            .expect("the Lv.6 [Machine] landed");
        assert_eq!(
            xros.stack().len(),
            2,
            "the material is its digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, xros.iid, Property::Rush),
            "Q1907: the LATER-entering Lv.6 [Machine] gains ＜Rush＞ from the aura"
        );
        assert!(
            crate::has_keyword(c, &reg, xros.iid, Property::Blitz),
            "Q1907: the granted [On Play] body fired for the later entrant and gave it ＜Blitz＞"
        );
    }

    // max_level's REVERSE direction: a Lv.7 [Machine] entering later, WITH a digivolution card,
    // gets neither payload — "level 6" is EXACT (min_level=6 AND max_level=6), not "level 6 or
    // higher". This is the mutation-matrix gap the Lv.5 negative case above cannot close: Lv.5
    // already fails the `min_level` half, so a broken (always-true) `max_level` check would still
    // pass that test. Lv.7 isolates the upper bound.
    #[test]
    fn a_level_7_later_entrant_above_max_level_gets_neither_payload() {
        let reg = Registry::new(vec![&CARD, &BLACK, &CYBORG5, &XROS_M7]);
        let mut g = aura_game();
        g.players[0].hand = vec!["BT9-102".into(), "T-CY5".into(), "T-XM7".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        let mut e = Engine::new(g, &reg);
        use_the_option(&mut e);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: Vec::new(),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMaterials { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let xros = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-XM7"))
            .expect("the Lv.7 [Machine] landed");
        assert_eq!(xros.stack().len(), 2, "it does have a digivolution card");
        assert!(
            !crate::has_keyword(c, &reg, xros.iid, Property::Rush),
            "above max_level: no ＜Rush＞ from the aura (collect_modifiers read point)"
        );
        assert!(
            !crate::has_keyword(c, &reg, xros.iid, Property::Blitz),
            "above max_level: the granted [On Play] body must not fire either \
             (collect_timed_aura_responders read point)"
        );
    }

    // The gate binds the GRANTED-EFFECT read point too, not only the modifier fold: a Lv.5 [Machine]
    // entering later WITH a digivolution card (so the granted body's own condition is satisfied)
    // gets neither ＜Rush＞ nor ＜Blitz＞.
    #[test]
    fn a_later_entrant_outside_the_gate_gets_neither_payload() {
        let reg = Registry::new(vec![&CARD, &BLACK, &CYBORG5, &XROS_M5]);
        let mut g = aura_game();
        g.players[0].hand = vec!["BT9-102".into(), "T-CY5".into(), "T-XM5".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        let mut e = Engine::new(g, &reg);
        use_the_option(&mut e);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: Vec::new(),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMaterials { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let xros = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-XM5"))
            .expect("the Lv.5 [Machine] landed");
        assert_eq!(xros.stack().len(), 2, "it does have a digivolution card");
        assert!(
            !crate::has_keyword(c, &reg, xros.iid, Property::Rush),
            "outside the level gate: no ＜Rush＞ from the aura"
        );
        assert!(
            !crate::has_keyword(c, &reg, xros.iid, Property::Blitz),
            "outside the level gate: the granted [On Play] must not fire for it either"
        );
    }

    // The recipient gate, both negatives: a Lv.5 [Machine] and a Lv.6 non-[Machine] entering later
    // get nothing — the aura is not "all of your Digimon".
    #[test]
    fn the_aura_gate_excludes_wrong_level_and_wrong_trait() {
        let reg = Registry::new(vec![&CARD, &BLACK, &CYBORG5, &MACHINE5, &BEAST6]);
        let mut g = aura_game();
        g.players[0].hand = vec!["BT9-102".into(), "T-CY5".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        // Both enter BEFORE the Option is used, so this is not a timing artefact — they simply do
        // not satisfy the criteria.
        g.players[0].battle.push(inst(2, &["T-M5"])); // Lv.5 [Machine]
        g.players[0].battle.push(inst(3, &["T-B6"])); // Lv.6 [Beast]
        let mut e = Engine::new(g, &reg);
        use_the_option(&mut e);
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Rush),
            "a Lv.5 [Machine] is outside the level gate"
        );
        assert!(
            !crate::has_keyword(c, &reg, 3, Property::Rush),
            "a Lv.6 [Beast] is outside the trait gate"
        );
    }

    // The aura is a turn effect: it ages out, and the ＜Rush＞ goes with it.
    #[test]
    fn the_aura_expires_at_end_of_turn() {
        let reg = Registry::new(vec![&CARD, &BLACK, &CYBORG5, &MACHINE6]);
        let mut g = aura_game();
        g.players[0].hand = vec!["BT9-102".into(), "T-CY5".into()];
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        g.players[0].battle.push(inst(2, &["T-M6"]));
        g.players[0].deck = vec!["T-BLK".into(), "T-BLK".into()];
        g.players[1].deck = vec!["T-BLK".into(), "T-BLK".into()];
        let mut e = Engine::new(g, &reg);
        use_the_option(&mut e);
        assert!(
            crate::has_keyword(e.committed(), &reg, 2, Property::Rush),
            "granted this turn"
        );
        let mut r = e.act(Action::Pass); // §6-5-1: pass ends p0's turn
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1, "the turn actually changed");
        assert!(c.timed_auras().is_empty(), "the aura aged out at turn end");
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Rush),
            "＜Rush＞ went with it"
        );
    }

    // [Security]: trash a play-cost-5 [Cyborg] Digimon → delete an opponent Digimon with play cost
    // ≤5; the cost-6 one is NOT a valid target.
    #[test]
    fn security_deletes_within_trashed_cost() {
        let reg = Registry::new(vec![&CARD, &BLACK, &CYBORG5, &FOE5, &FOE6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BLK"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-F5"])); // play cost 5 → deletable
        g.players[1].battle.push(inst(11, &["T-F6"])); // play cost 6 → NOT deletable
        g.players[0].hand = vec!["T-CY5".into()]; // a [Cyborg] Digimon (play cost 5) to trash
        g.players[0].security = vec!["BT9-102".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        !options.contains(&11),
                        "the cost-6 Digimon is not a valid target (trashed cost 5)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-5 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-6 Digimon survives"
        );
    }
}
