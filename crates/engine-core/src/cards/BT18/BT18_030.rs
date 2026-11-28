//! BT18-030 Candlemon（キャンドモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2 /
//!   Rookie / Data / [Flame].
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 yellow card with the [Data] trait and
//!   1 card with the [Witchelny] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] [All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny]
//!   trait would leave the battle area by your opponent's effects, by trashing your top security card,
//!   it doesn't leave.
//! [Security] (none)
//! Q&A: Q2953 — you MUST add as many cards to your hand as possible (each slot is mandatory when filled).
//!
//! References: §2-3-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_030::GROUP_YELLOW_DATA;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_030::GROUP_WITCHELNY;

use crate::decision::prompt::catalog::bt18_030::ADD_WITCHELNY;
use crate::decision::prompt::catalog::bt18_030::ADD_YELLOW_DATA;
use crate::decision::prompt::catalog::bt18_030::PREVENT_GATE;

/// "a yellow card with the [Data] trait" — [Data] is the §2-3-2 attribute cell, and that cell IS one
/// of the card's traits, so `base_traits` matches it (same reading as BT18-098 Dragon's Roar).
fn yellow_data_trait(d: &impl CardTraits) -> bool {
    d.printed_colors().contains(&Color::Yellow)
        && crate::card_query::catalog::bt18_030::TRAIT_EXACT_1.matches(&d)
}
/// "a card with the [Witchelny] trait" — [Witchelny] IS a digi-type, any card type.
fn witchelny(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt18_030::TRAIT_EXACT_2.matches(&d)
}
/// The carrier (host top) is "a yellow Digimon with the [Data] (attribute) or [Witchelny] (trait)".
fn carrier_yellow_data_or_witchelny(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.printed_colors().contains(&Color::Yellow)
        && (crate::card_query::catalog::bt18_030::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt18_030::TRAIT_EXACT_2.matches(&d))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // ONE window: slot 1 a yellow [Data]-trait card, slot 2 a [Witchelny]-trait card —
            // each mandatory when present (Q2953); "a DIFFERENT revealed card" is the window's
            // unconditional cross-role exclusion. Slot 1 is pre-filtered so it can't take slot 2's only
            // candidate — yellow Data-attribute [Witchelny] wizards sit in BOTH sets, and Q2953's "as
            // many as possible" forces the 2-add maximum.
            let data_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, yellow_data_trait);
            let witchelny_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, witchelny);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_YELLOW_DATA.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_DATA.clone()),
                            eligible: joint_first_role_cands(&data_offsets, &witchelny_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_WITCHELNY.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_WITCHELNY.clone()),
                            eligible: witchelny_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-trigger ("this Digimon would leave")
        }
        // "by your opponent's effects" — only when the leave is caused by the OPPONENT's effect, not the
        // controller's own (`by_player != Some(controller)`; a battle/rule leave has `by_player == None`,
        // which this also excludes — "by your opponent's EFFECTS").
        if by_player == Some(ctx.controller) || by_player.is_none() {
            return false;
        }
        // "this yellow Digimon with the [Data] or [Witchelny] trait" — gate on the carrier's top.
        if !top_card_def(ctx.game, ctx.registry, me)
            .is_some_and(|d| carrier_yellow_data_or_witchelny(&d))
        {
            return false;
        }
        // §15-7 cost = trash the controller's top security card: unpayable with empty security.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-030",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 yellow card with the [Data] trait and 1 card with the [Witchelny] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「データ種」を持つ黄のカード1枚と特徴に「ウィッチェルニー」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「數據種」特徵的黃色卡片和1張擁有「威徹爾尼」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“数据种”特征的黄色卡牌和1张拥有“威彻尔尼”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this yellow Digimon with the [Data] or [Witchelny] trait would leave the battle area by your opponent's effects, by trashing your top security card, it doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「データ種」/「ウィッチェルニー」を持つ黄のこのデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］擁有「數據種」/「威徹爾尼」特徵黃色的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当拥有“数据种”/“威彻尔尼”特征的此黄色数码宝贝因对方效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow card with the [Data] DIGI-TYPE (NOT just the attribute).
    static YELLOW_DATA: CardDef = CardDef {
        number: "T-YD",
        name: "Yellowdatamon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        attribute: Attribute::Data, // §2-3-2: [Data] is the attribute cell, which IS a trait
        ..CardDef::EMPTY
    };
    // A yellow non-Data, non-Witchelny card — must NOT match the [Data]/[Witchelny] gate (revert-proof:
    // the buggy `base_traits=="データ種"` reading matched neither real card, so this pins the fix).
    static YELLOW_PLAIN: CardDef = CardDef {
        number: "T-YP",
        name: "Yellowplainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        attribute: Attribute::Vaccine,
        ..CardDef::EMPTY
    };
    static WITCHELNY: CardDef = CardDef {
        number: "T-WI",
        name: "ウィッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WITCHELNY],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier that has the [Witchelny] trait + is yellow → the inherited prevent is live while it
    // sits on top of Candlemon.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WITCHELNY],
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes the controller's iid 1 by effect (an opp-effect leave).
    // Colourless test Option so its §4-22 colour requirement is trivially met (the opponent has no
    // field Digimon to supply colours).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive_grouped(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // §2-3-2: [Data] is the attribute cell, which IS a trait: the predicates must match a card whose
    // `attribute == Data` (with NO "Data" in `traits`) and reject a yellow non-Data card. Reverting to
    // the `base_traits=="データ種"` reading flips both (a real Data card has no "Data" trait).
    #[test]
    fn data_predicate_reads_attribute_not_trait() {
        let matches_field = |def: &'static CardDef| {
            let registry = Registry::new(vec![def]);
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![def.number.to_owned()]));
            let field = FieldCard::at(&game, &registry, 1).expect("field instance");
            carrier_yellow_data_or_witchelny(&field)
        };

        assert!(
            yellow_data_trait(&crate::LiveCard::loose(&YELLOW_DATA)),
            "yellow [Data]-attribute card matches"
        );
        assert!(
            !yellow_data_trait(&crate::LiveCard::loose(&YELLOW_PLAIN)),
            "yellow non-Data card does NOT match"
        );
        assert!(
            matches_field(&YELLOW_DATA),
            "carrier gate accepts a yellow [Data]-attribute Digimon"
        );
        assert!(
            !matches_field(&YELLOW_PLAIN),
            "carrier gate rejects a yellow non-Data, non-Witchelny Digimon"
        );
    }

    // [On Play]: reveal yellow-[Data] + [Witchelny] + plain → add both, plain to deck bottom.
    #[test]
    fn on_play_adds_data_and_witchelny() {
        let reg = Registry::new(vec![&CARD, &YELLOW_DATA, &WITCHELNY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-030".into()];
        // top→bottom: top = last element. offsets 0/1/2 = YD / WI / PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-WI".into(), "T-YD".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YD"),
            "yellow [Data] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WI"),
            "[Witchelny] added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // Q2953 joint satisfiability: the reveal holds an overlap card (a yellow Data-attribute
    // [Witchelny] wizard — in BOTH slots) and a yellow-Data-only card; slot 2 has NO other
    // candidate. LOAD-BEARING ordering: the overlap card is ON TOP, so the greedy answer takes
    // it for slot 1 and starves slot 2 unless the pre-filter removes it from slot 1.
    #[test]
    fn overlap_prefilter_keeps_witchelny_slot_fillable() {
        // Yellow + Data ATTRIBUTE + [Witchelny] trait — the BT18-036 Wizardmon shape.
        static WIZ: CardDef = CardDef {
            number: "T-WIZ",
            name: "Wizarmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            attribute: Attribute::Data,
            traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::WITCHELNY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &WIZ, &YELLOW_DATA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-030".into()];
        // offsets 0/1/2 (top→down) = WIZ (overlap) / T-YD (slot-1-only) / PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-YD".into(), "T-WIZ".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YD"),
            "the yellow-Data-only card fills slot 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WIZ"),
            "the overlap wizard is kept for (and added by) the [Witchelny] slot"
        );
    }

    // Inherited [All Turns]: an opponent effect deletes the carrier → trash top security → it doesn't leave.
    #[test]
    fn inherited_prevents_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_DELETE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Candlemon as a dv-card under the [Witchelny] carrier (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT18-030", "T-CAR"]));
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: trash top security to prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did NOT leave"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed (cost)"
        );
    }

    // Declining the gate → the carrier leaves (deleted), security untouched.
    #[test]
    fn declining_lets_it_leave() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_DELETE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-030", "T-CAR"]));
        g.players[0].security = vec![SecCard::down("T-PLN".into())];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier left (deleted)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "security untouched (declined)"
        );
    }
}
