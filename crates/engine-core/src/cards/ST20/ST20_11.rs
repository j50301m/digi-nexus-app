//! ST20-11 WarGreymon ACE（ウォーグレイモンACE） — Black/Red Digimon, Lv.6, DP 12000, play cost 7, Mega,
//! [Dragonkin/ADVENTURE/Hero], Vaccine.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[ADVENTURE]/[Hero] trait: Cost 3
//!         {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play] [When Digivolving] Until your opponent's turn ends, for every 2 colors your
//!           Tamers have, their Digimon's effects don't affect 1 of your Digimon.
//!         [When Digivolving] [When Attacking] Delete 1 of your opponent's lowest DP Digimon.
//!         [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to
//!           an area other than those, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26, template ST15-12): pick one
//!   controller Digimon satisfying a printed line (only the COST is waived) and digivolve it into
//!   this card for cost 0.
//!
//! - effect[3]/[4] `[When Digivolving]` + `[When Attacking]` (same run, no OPT): delete 1
//!   opponent Digimon with the lowest EFFECTIVE DP — a single lowest is taken automatically,
//!   a DP tie is a mandatory pick.
//!
//! - properties: ＜Blast Digivolve＞ icon + ＜Overflow (-4)＞ (the `[Special Rule]` line is the
//!   Property, not a textual effect; enforced by A4).
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_11::DELETE_LOWEST_DP_PROMPT;
use crate::decision::prompt::catalog::st20_11::PROTECT_PICK_PROMPT;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    // §16-26: a source must meet a printed requirement line (only the cost is waived).
    let sources = ctx.blast_digivolve_sources("ST20-11");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining the sole hand
    // counter declines the counter itself (single-counter collapse, see ST15-12).
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn grant_color_scaled_immunity(ctx: &Ctx) -> RunResult {
    // "for every 2 colors your Tamers have" — all your Tamers, distinct colours, halved down.
    let n = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true) / 2;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Mandatory ("… don't affect 1 of your Digimon" per 2 colours, one immunity each): choose
    // exactly min(N, count). When every Digimon is covered there is no real choice — take all.
    let k = n.min(yours.len());
    let targets = if k == yours.len() {
        yours
    } else {
        ctx.pick_from_iids_prompt(yours, k as u8, k as u8, &PROTECT_PICK_PROMPT)?
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets,
        immunity: Immunity::OpponentDigimonEffects,
        // "Until your opponent's turn ends" — read off the LIVE turn: a Blast counter resolves
        // this on the opponent's turn (→ ThisTurn), the main-line play on yours (→ UntilNextTurn).
        duration: until_their_turn_end(ctx),
    }]))
}

fn delete_lowest_dp(ctx: &Ctx) -> RunResult {
    // "lowest DP" reads the current EFFECTIVE DP (§2-5), not the printed value.
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon → skip
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    // Mandatory delete: a single lowest is taken automatically; only a DP tie is a real choice.
    if ties.len() == 1 {
        return Ok(match ties.first() {
            Some(only) => Outcome::Sequence(vec![Op::Delete { iid: only.clone() }]),
            None => Outcome::Nothing,
        });
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(ties, 1, 1, &DELETE_LOWEST_DP_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST20-11",
    name: "ウォーグレイモンACE",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["アドベンチャー"],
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
            level: Some(5),
            cost: 3,
            traits: &["ヒーロー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Black],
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
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::ADVENTURE,
        crate::TypeTrait::HERO,
    ],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "WarGreymon" too.
    also_named: &["ウォーグレイモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[4, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] Delete 1 of your opponent's lowest DP Digimon.",
                "【進化時】【アタック時】最もDPの低い相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】消滅對方1隻DP值最低的數碼寶貝。",
                "【进化时】【攻击时】消灭对方1只DP最低的数码宝贝。",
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
                "[On Play] [When Digivolving] Until your opponent's turn ends, for every 2 colors your Tamers have, their Digimon's effects don't affect 1 of your Digimon.",
                "【登場時】【進化時】相手のターン終了まで、自分のテイマーの色2色ごとに、自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【登場時】【進化時】在對方回合結束前，我方馴獸師每有2種顏色，我方1隻數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】直到对方的回合结束为止，我方的驯兽师每有2种颜色，我方1只数码宝贝不受到对方数码宝贝的效果影响。",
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
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_color_scaled_immunity(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_color_scaled_immunity(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_dp(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 with the [ADVENTURE] trait — satisfies WarGreymon's first printed line.
    static SRC5_ADV: CardDef = CardDef {
        number: "T-SRC5A",
        name: "AdvUltimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Lv.5 with the [Hero] trait — satisfies the [Hero] line. GREEN (not Black/Red) so it matches
    // ONLY that trait line, not the Black/Red same-colour line — otherwise two lines at
    // distinct costs (Hero 3, colour 4) would raise a §8-1-2-1 line choice the test doesn't drive.
    static SRC5_HERO: CardDef = CardDef {
        number: "T-SRC5H",
        name: "HeroUltimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    // A plain Black Lv.5 with NEITHER [ADVENTURE] nor [Hero] — matches ONLY the restored
    // same-colour line (Black Lv.5, cost 4), so the cost it pays pins that line (not the trait cost 3).
    static SRC5_PLAIN: CardDef = CardDef {
        number: "T-SRC5P",
        name: "Plainultimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_RY: CardDef = CardDef {
        number: "T-TMRY",
        name: "RedYellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_GB: CardDef = CardDef {
        number: "T-TMGB",
        name: "GreenBlackTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_4K: CardDef = CardDef {
        number: "T-OPP4K",
        name: "Opp4kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_3K: CardDef = CardDef {
        number: "T-OPP3K",
        name: "Opp3kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_5K: CardDef = CardDef {
        number: "T-OPP5K",
        name: "Opp5kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_and_ace_name_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST20-11"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        // §2-3-1-4 alias: "WarGreymon" matches (this is what ST20-10's grant relies on).
        assert!(crate::test_name_is(&CARD, "ウォーグレイモン"));
        assert!(crate::test_name_is(&CARD, "ウォーグレイモンACE"));
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, the defender
    // digivolves their Lv.5 [ADVENTURE] into WarGreymon for cost 0; the [When Digivolving]
    // lowest-DP delete then auto-takes the attacker (the sole opponent Digimon).
    #[test]
    fn blast_counter_digivolves_from_hand_during_an_attack() {
        let reg = Registry::new(vec![&CARD, &SRC5_ADV, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // p0 attacker
        let mut src = stack_of(2, &["T-SRC5A"]); // suspended so it can be attacked
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST20-11".into()];
        g.players[1].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // The single hand counter goes straight to its optional source pick (ST15-12 collapse).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("ADVENTURE"))
            .expect("the original printed condition is offered");
        let mut r = e.answer_choice(Answer::Number(selected as i32));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        let c = e.committed();
        let inst = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["T-SRC5A", "ST20-11"],
            "blast-digivolved into WarGreymon on the [ADVENTURE] line"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "ST20-11"),
            "left the hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "[When Digivolving] auto-deleted the attacker (the sole, lowest-DP opponent Digimon)"
        );
    }

    // box #1 [On Play] immunity (real drive): playing WarGreymon ACE from hand runs the same body —
    // 4 distinct Tamer colours ⇒ exactly 2 of your Digimon become immune to opponent Digimon effects.
    #[test]
    fn on_play_immunity_scales_with_tamer_colors() {
        let reg = Registry::new(vec![&CARD, &ALLY, &TAMER_RY, &TAMER_GB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 7; // play cost 7
        g.next_iid = 40;
        g.players[0].battle.push(stack_of(3, &["T-ALLY"]));
        g.players[0].battle.push(stack_of(4, &["T-ALLY"]));
        g.players[0].battle.push(stack_of(5, &["T-TMRY"])); // Red+Yellow
        g.players[0].battle.push(stack_of(6, &["T-TMGB"])); // Green+Black → 4 colours, N = 2
        g.players[0].hand = vec!["ST20-11".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![3, 4])], // protect exactly 2 of the 3 candidates
        );
        let c = e.committed();
        let immune = |iid: crate::Iid| {
            crate::collect_modifiers(c, &reg, iid)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        };
        assert!(immune(3) && immune(4), "both picked Digimon are protected");
        assert!(
            !immune(40),
            "the unpicked one (the played WarGreymon itself) is not"
        );
        assert_eq!(c.memory, 0, "the play cost 7 was paid");
    }

    // [When Digivolving] immunity: 4 distinct Tamer colours ⇒ 2 protected Digimon, picked
    // among 3 candidates; the grant rides as an UntilNextTurn buff (fired on your turn, so it
    // survives until the OPPONENT's turn ends). Also exercises the [Hero] digivolve line.
    #[test]
    fn immunity_scales_with_tamer_colors_until_their_turn_end() {
        let reg = Registry::new(vec![&CARD, &SRC5_HERO, &ALLY, &TAMER_RY, &TAMER_GB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-SRC5H"])); // digivolves on the [Hero] line
        g.players[0].battle.push(stack_of(3, &["T-ALLY"]));
        g.players[0].battle.push(stack_of(4, &["T-ALLY"]));
        g.players[0].battle.push(stack_of(5, &["T-TMRY"])); // Red+Yellow
        g.players[0].battle.push(stack_of(6, &["T-TMGB"])); // Green+Black → 4 colours, N = 2
        g.players[0].hand = vec!["ST20-11".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1, 3])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2, "the [Hero] trait line cost 3 was paid (5 → 2)");
        let immune = |iid: crate::Iid| {
            crate::collect_modifiers(c, &reg, iid)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        };
        assert!(immune(1), "picked Digimon #1 is protected");
        assert!(immune(3), "picked Digimon #2 is protected");
        assert!(!immune(4), "the unpicked Digimon is not protected");
        // Fired on YOUR turn ⇒ UntilNextTurn, i.e. it survives this turn's end and lapses at
        // the end of the opponent's turn.
        let wg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            wg.buffs().iter().any(|b| {
                matches!(b.kind, BuffKind::Immune(Immunity::OpponentDigimonEffects))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)
            }),
            "the immunity buff lasts until the opponent's turn ends"
        );
    }

    // Box coverage: effect[1] `[On Play]` — the same colour-scaled immunity grant on the
    // play trigger (the sibling above drives `Action::Digivolve`, i.e. effect[2]).
    #[test]
    fn on_play_grants_color_scaled_immunity() {
        let reg = Registry::new(vec![&CARD, &ALLY, &TAMER_RY, &TAMER_GB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // play cost 7 → 3
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(3, &["T-ALLY"]));
        g.players[0].battle.push(stack_of(4, &["T-ALLY"]));
        g.players[0].battle.push(stack_of(5, &["T-TMRY"])); // Red+Yellow
        g.players[0].battle.push(stack_of(6, &["T-TMGB"])); // Green+Black → 4 colours, N = 2
        g.players[0].hand = vec!["ST20-11".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![3, 4])], // protect exactly 2
        );
        let c = e.committed();
        let immune = |iid: crate::Iid| {
            crate::collect_modifiers(c, &reg, iid)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        };
        assert!(immune(3) && immune(4), "both picked Digimon are protected");
        assert!(
            !immune(50),
            "the freshly played WarGreymon was not among the picks"
        );
        assert_eq!(c.memory, 10 - 7, "the play cost was paid");
    }

    // [When Attacking]: "lowest DP" reads EFFECTIVE DP — a debuffed 4000 ties the printed 3000,
    // making the tie a mandatory pick; the chosen one is deleted, the other tie survives.
    #[test]
    fn when_attacking_deletes_lowest_effective_dp_with_tie_pick() {
        let reg = Registry::new(vec![&CARD, &OPP_4K, &OPP_3K, &OPP_5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST20-11"])); // 12000 attacker
        let mut debuffed = stack_of(2, &["T-OPP4K"]);
        debuffed.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-1000),
            crate::DurationData::ThisTurn, // 4000 − 1000 = 3000 effective → ties the printed 3000
        ));
        g.players[1].battle.push(debuffed);
        g.players[1].battle.push(stack_of(3, &["T-OPP3K"]));
        let mut target = stack_of(4, &["T-OPP5K"]); // the (suspended) attack target, DP 5000
        target.suspended = true;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(4),
            }),
            StepResult::AwaitDecision
        );
        // The 3000-effective tie {2, 3} is a mandatory pick — choose iid 3.
        let mut r = e.answer_choice(Answer::Iids(vec![3]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "chosen tie deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "other tie survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 4),
            "the attack target lost the 12000-vs-5000 battle"
        );
    }

    // §4-19 ＜Overflow (-4)＞: leaving the field costs the controller 4 memory.
    #[test]
    fn overflow_loses_4_memory_when_leaving_the_field() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        let mut wg = stack_of(1, &["ST20-11"]);
        wg.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-12000),
            crate::DurationData::ThisTurn, // §17-1-3-1: 0 DP → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(wg);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "WarGreymon left (0 DP)"
        );
        assert_eq!(c.memory, 1, "Overflow(-4): p0 lost 4 memory (5 → 1)");
    }

    // (B4): the restored same-colour cost-area line costs 4 — DIFFERENT from the
    // [Special Digivolution Condition] trait line (cost 3). A plain Black Lv.5 (no [ADVENTURE]/
    // [Hero]) matches ONLY the colour line, so it pays the authoritative 4. Reverting the line's
    // cost to the trait cost 3 (or dropping the line) breaks this — `memory` would not be 1.
    #[test]
    fn same_colour_line_pays_authoritative_cost_4() {
        let reg = Registry::new(vec![&CARD, &SRC5_PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-SRC5P"])); // black Lv.5, no special trait
        g.players[0].hand = vec!["ST20-11".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolution draw
        let mut e = Engine::new(g, &reg);
        // No tamers / no opponent ⇒ both [When Digivolving] effects are no-ops (no decision).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "the same-colour line cost 4 was paid (5 → 1), NOT the trait-line cost 3"
        );
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["T-SRC5P", "ST20-11"],
            "digivolved via the colour line"
        );
    }
}
