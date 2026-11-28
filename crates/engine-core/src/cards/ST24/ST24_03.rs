//! ST24-03 Gaogamon（ガオガモン） — Blue Digimon, Lv.4, DP 5000, play cost 4, Champion, [Beast][DATA SQUAD],
//! Data, rarity U.
//! Digivolve: Blue Lv.3: Cost 2 (DB colour line) + Lv.3 w/[DATA SQUAD] trait: Cost 2
//!            (a distinct trait condition; equal prices do not merge the two conditions).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//!         [On Play] [When Digivolving] You may return 1 of your opponent's level 3 Digimon
//!         to the hand. Then, you may place the top card of your deck face down under any of
//!         your [DATA SQUAD] trait Tamers.
//! Inherited: [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//! JA effect: 【登場時】【進化時】Lv.3の相手のデジモン1体を手札に戻せる。その後、自分のデッキの
//!            上から1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置ける。
//! JA inherited: 【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫（自分のデッキから
//!               カードを1枚引く）。
//!
//! - ONE body on TWO self-triggers (`OnPlay` + `WhenDigivolving`, no OPT — each fires
//!   independently, the ST22-13 separate-effects idiom).
//!
//! - Inherited: the ST24-02 box word-for-word — a mandatory live-hand-≤7 draw; a failed
//!   condition spends no OPT (§15-14-1, only an op-producing run marks it).
//!
//! References: §15-7, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_03::RETURN_PICK;

use crate::decision::prompt::catalog::st24_03::PLACE_TAMER_PICK;

/// The controller's battle-area Tamers with the [DATA SQUAD] trait (storage targets).
fn ds_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer() && data_squad(&d, &crate::card_query::catalog::st24_03::TRAIT_EXACT_1)
            })
        })
        .map(|inst| inst.iid())
        .collect()
}

// [On Play] [When Digivolving] You may return 1 opponent level-3 Digimon to the hand.
// Then (independent), you may place the deck top face down under a [DATA SQUAD] Tamer.
fn bounce_then_store(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "You may return 1 of your opponent's level 3 Digimon to the hand."
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    if !ctx.all_digimons(filter.clone()).is_empty()
        && let Some(target) = ctx.pick_digimon_prompt(filter, true, &RETURN_PICK)?
    {
        ops.push(Op::ReturnToHand { iid: target });
    }
    if ops.is_empty() {
        store_after_first(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| store_after_first(ctx)))
    }
}

fn store_after_first(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // ja 「…戻せる。その後、…置ける。」: an independent optional — runs whether or not the
    // bounce happened. Skipped silently with an empty deck or no [DATA SQUAD] Tamer.
    let deck_has_cards = ctx.game.deck_len(ctx.controller) > 0;
    let tamers = ds_tamers(ctx);
    if deck_has_cards && !tamers.is_empty() {
        let tamer = ctx
            .pick_from_iids_prompt(tamers, 0, 1, &PLACE_TAMER_PICK)?
            .into_iter()
            .next();
        if let Some(tamer) = tamer {
            ops.push(Op::PlaceUnderTamerFacedownFromDeckTop { tamer });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

// Inherited [When Attacking] [Once Per Turn]: if your hand has 7 or fewer cards, <Draw 1>.
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST24-03",
    name: "ガオガモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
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
            colors: &[],
            level: Some(3),
            cost: 2,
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
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may return 1 of your opponent's level 3 Digimon to the hand. Then, you may place the top card of your deck face down under any of your [DATA SQUAD] trait Tamers.",
                "【登場時】【進化時】Lv.3の相手のデジモン1体を手札に戻せる。その後、自分のデッキの上から1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置ける。",
                "【登場時】【進化時】可將對方1隻Lv.3的數碼寶貝放回手牌。之後，可以從我方卡組上面將1張卡片背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面。",
                "【登场时】【进化时】可以将对方1只Lv.3的数码宝贝放回到其手牌中。此后，可以将我方卡组最上方的1张卡牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方。",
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
                run: |ctx| bounce_then_store(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| bounce_then_store(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DS_TAMER: CardDef = CardDef {
        number: "T-DST",
        name: "Squadtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // An opponent Lv.3 — the bounce target.
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 — must never be a candidate ("level 3" is exact).
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A blue Lv.3 digivolve source (the colour line accepts it).
    static B3: CardDef = CardDef {
        number: "T-B3",
        name: "Bluethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DS_TAMER, &OPP3, &OPP4, &B3, &FILLER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [On Play], both halves accepted: the Lv.3 (and ONLY the Lv.3) is offered and bounced
    // (its digivolution card goes to the trash, §4-7-8), then the deck top is stored face
    // down under the [DATA SQUAD] Tamer.
    #[test]
    fn on_play_bounces_level_three_then_stores_deck_top() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-DST"]));
        g.players[0].hand = vec!["ST24-03".into()];
        g.players[0].deck = vec!["T-D1".into(), "T-D2".into()]; // tail = top
        g.players[1].battle = vec![inst(8, &["T-FILL", "T-OPP3"]), inst(9, &["T-OPP4"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(RETURN_PICK.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![8],
                    "only the Lv.3 qualifies — never the Lv.4"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![8]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PLACE_TAMER_PICK.text().clone())
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 8));
        assert!(
            e.game().players[1]
                .hand
                .iter()
                .any(|card| card.number() == "T-OPP3")
        );
        assert!(
            e.game().players[1]
                .trash
                .iter()
                .any(|card| card.number() == "T-FILL")
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .unwrap()
                .stored_facedown()
                .is_empty()
        );
        let serialized = serde_json::to_string(&e.snapshot()).unwrap();
        let mut declined = Engine::restore(serde_json::from_str(&serialized).unwrap(), &reg);
        assert_eq!(
            declined.answer_choice(Answer::Iids(vec![])),
            StepResult::Idle
        );
        assert!(
            !declined.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 8)
        );
        assert!(
            declined.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .unwrap()
                .stored_facedown()
                .is_empty()
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle); // Even a sole optional host is chosen.
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the Lv.3 stack left the field"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPP3".to_string()),
            "the top card returned to the OWNER's hand"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "§4-7-8: the digivolution card under it was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-D2".to_string()]),
            "the deck TOP went face down under the Tamer"
        );
        assert_eq!(c.players[0].deck, vec!["T-D1".to_string()]);
    }

    // The load-bearing ja ruling 「戻せる。その後、…置ける。」: DECLINING the bounce still
    // offers the placement — the "Then" sentence is independent, not gated on the bounce.
    #[test]
    fn declining_the_bounce_still_offers_the_placement() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-DST"]));
        g.players[0].hand = vec!["ST24-03".into()];
        g.players[0].deck = vec!["T-D1".into()];
        g.players[1].battle = vec![inst(8, &["T-OPP3"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let r = e.answer_choice(Answer::Iids(vec![])); // decline the bounce
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PLACE_TAMER_PICK.text().clone()),
            "the placement gate still arrives"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 8),
            "nothing bounced"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().len()),
            Some(1),
            "the placement still happened"
        );
    }

    // No opponent Lv.3 AND no [DATA SQUAD] Tamer: the whole box is silent.
    #[test]
    fn nothing_to_do_asks_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST24-03".into()];
        g.players[0].deck = vec!["T-D1".into()];
        g.players[1].battle = vec![inst(9, &["T-OPP4"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no decision at all"
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "deck untouched");
        assert!(c.players[1].battle.iter().any(|i| i.iid == 9));
    }

    // [When Digivolving] fires the same body (the trait/colour lines both cost 2 — M1
    // collapses them to one forced choice, then the box runs).
    #[test]
    fn when_digivolving_fires_the_same_body() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-B3"]), inst(5, &["T-DST"])];
        g.players[0].hand = vec!["ST24-03".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle = vec![inst(8, &["T-OPP3"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(RETURN_PICK.text().clone()),
            "[When Digivolving] reached the bounce gate"
        );
        r = e.answer_choice(Answer::Iids(vec![8]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid the cost-2 line");
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 8), "bounced");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().len()),
            Some(1),
            "stored the deck top"
        );
    }

    // Inherited [When Attacking] [Once Per Turn]: hand ≤ 7 → a mandatory draw.
    #[test]
    fn inherited_draws_when_hand_small() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["ST24-03", "T-OPP4"])];
        g.players[0].hand = vec!["T-FILL".into(); 7];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            8,
            "drew 1 at exactly 7 cards"
        );
    }
}
