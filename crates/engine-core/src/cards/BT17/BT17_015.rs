//! BT17-015 WarGreymon（ウォーグレイモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Mega / Vaccine / [Dragonkin].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: [特殊進化] 〔進化〕名称に「グレイモン」を含むLv.5:コスト3
//! このカードが登場するとき、名称に「八神太一」を含む自分のテイマーがいるなら、支払う登場コスト-3。【登場時】【進化時】以下の効果から1つを発揮する。・DP8000以下の相手のデジモン1体を消滅させる。・自分の「ガブモン」1体を手札の「メタルガルルモン」に進化条件を無視してコストを支払わずに進化できる。
//! Inherited: 【アタック時】[ターンに1回]このデジモンが名称に「オメガモン」を含むなら、相手のセキュリティを上から1枚破棄する。
//! Security: (none)

use crate::card_query::catalog::bt17_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_015::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_015::GABUMON_PICK;
use crate::decision::prompt::catalog::bt17_015::METALGARURUMON_PICK;
use crate::decision::prompt::catalog::bt17_015::MODE_DELETE;
use crate::decision::prompt::catalog::bt17_015::MODE_GABUMON_JUMP;
use crate::decision::prompt::catalog::bt17_015::MODE_PROMPT;

/// "a Tamer with [Tai Kamiya] in its name" among the controller's face-up battle-area Tamers.
fn has_tai_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_1))
    })
}

fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT17-015" {
        return Ok(Outcome::Nothing);
    }
    if !has_tai_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(3)))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // §15-1 "Activate 1 of the effects below" — a two-mode choice; both modes are selectable (Q2743).
    let mode = ctx.pick_mode_prompt(&[&MODE_DELETE, &MODE_GABUMON_JUMP], &MODE_PROMPT)?;
    if mode == 0 {
        // "Delete 1 of your opponent's Digimon with 8000 DP or less." (Mandatory when a target exists.)
        return Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )? {
                Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                None => Outcome::Nothing,
            },
        );
    }
    // Mode 1: "1 of your [Gabumon] may digivolve into [MetalGarurumon] in the hand, ignoring its
    // digivolution requirements and without paying the cost." Candidate-empty (no [Gabumon] OR no
    // [MetalGarurumon] in hand) ⇒ the mode resolves doing nothing (Q2743).
    let p = ctx.controller;
    let gabumon: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() && d.matches_name(&query::NAME_EXACT_GABUMON))
        })
        .map(|i| i.iid())
        .collect();
    let gabumon: Vec<_> = gabumon
        .into_iter()
        .filter(|source| {
            !ctx.effect_digivolve_candidates(
                source,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt17_015::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::NAME_EXACT_METALGARURUMON.matches(&d),
            )
            .is_empty()
        })
        .collect();
    if gabumon.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(gabumon, 1, 1, &GABUMON_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_015::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_METALGARURUMON.matches(&d),
    );
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &METALGARURUMON_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let hand_index = cands[pos];
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: source,
        hand_index,
        payment: Payment::WithoutPaying, // "without paying the cost", "ignoring its digivolution requirements",
        requirements: crate::effect_evolution::catalog::bt17_015::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Omnimon] in its name" — the carrier's effective TOP-card name (alias-aware).
    let is_omnimon = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_OMNIMON));
    if !is_omnimon {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    if ctx.game.security_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-015",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name: Cost 3
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, trash the top card of your opponent's security stack.",
                "【アタック時】[ターンに1回]このデジモンが名称に「オメガモン」を含むなら、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「奧米加獸」，從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“奥米加兽”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Activate 1 of the effects below:・Delete 1 of your opponent's Digimon with 8000 DP or less.・1 of your [Gabumon] may digivolve into [MetalGarurumon] in the hand, ignoring its digivolution requirements and without paying the cost.",
                "【登場時】【進化時】以下の効果から1つを発揮する。・DP8000以下の相手のデジモン1体を消滅させる。・自分の「ガブモン」1体を手札の「メタルガルルモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【登場時】【進化時】發揮以下其中1種効果。・消滅對方1隻DP值8000以下的數碼寶貝。・我方1隻「加布獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「鋼鐵加魯魯獸」。",
                "【登场时】【进化时】选择以下的1个效果发动。\n·消灭对方1只DP不高于8000的数码宝贝。\n·可以将我方1只“加布兽”无视进化条件且不支付费用进化成手牌中的“钢铁加鲁鲁兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you have a Tamer with [Tai Kamiya] in its name, reduce the play cost by 3.",
                "このカードが登場するとき、名称に「八神太一」を含む自分のテイマーがいるなら、支払う登場コスト-3。",
                "這張卡片登場時，若場上存在我方名稱包含「八神太一」的馴獸師，耗費登場消耗值-3。",
                "当此卡牌将要登场时，若我方场上存在名称中包含“八神太一”的驯兽师，则需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON5: CardDef = CardDef {
        number: "T-GR5",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static METALGARURUMON: CardDef = CardDef {
        number: "T-MG",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        // A deliberately UN-matchable printed line so the jump genuinely ignores requirements.
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive(e: &mut Engine<'_>, mut r: StepResult, mode: i32, iid_pick: crate::Iid) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(mode)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![iid_pick])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [WouldBePlayed]: a [Tai Kamiya] Tamer in play reduces the play cost by 3 (11 → 8).
    #[test]
    fn tai_tamer_reduces_play_cost_by_three() {
        let reg = Registry::new(vec![&CARD, &TAI, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAI"]));
        g.players[0].hand = vec!["BT17-015".into()];
        g.players[1].battle.push(inst(10, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // Mode 0 deletes the ≤8000 opponent (iid 10).
        let r = drive(&mut e, r, 0, 10);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            11 - 8,
            "play cost reduced by 3 (11 → 8) by the [Tai Kamiya] Tamer"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 opponent was deleted"
        );
    }

    // [WouldBePlayed]: without a [Tai Kamiya] Tamer, the full cost is paid.
    #[test]
    fn no_tai_full_cost() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-015".into()];
        g.players[1].battle.push(inst(10, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive(&mut e, r, 0, 10);
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            11 - 11,
            "full cost paid (no reduction)"
        );
    }

    // [When Digivolving] mode 1: a [Gabumon] in play digivolves into the hand [MetalGarurumon] for
    // free, ignoring requirements.
    #[test]
    fn mode_one_gabumon_jumps_into_metalgarurumon() {
        let reg = Registry::new(vec![&CARD, &GREYMON5, &GABUMON, &METALGARURUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GR5"])); // the source → becomes WarGreymon
        g.players[0].battle.push(inst(2, &["T-GABU"])); // the [Gabumon] (mode-1 source)
        g.players[0].hand = vec!["BT17-015".into(), "T-MG".into()];
        g.players[0].deck = vec!["T-GR5".into(); 2]; // §8-1-3 draws (x2 digivolves)
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Mode 1, the [Gabumon] is iid 2.
        let r = drive(&mut e, r, 1, 2);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let gabu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Gabumon stack");
        assert_eq!(
            gabu.stack_top().map(String::as_str),
            Some("T-MG"),
            "Gabumon jumped into MetalGarurumon"
        );
    }

    // [When Digivolving] mode 1 with NO [Gabumon] → the mode resolves doing nothing (Q2743).
    #[test]
    fn mode_one_with_no_gabumon_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GREYMON5, &METALGARURUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GR5"]));
        g.players[0].hand = vec!["BT17-015".into(), "T-MG".into()];
        g.players[0].deck = vec!["T-GR5".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = drive(&mut e, r, 1, 99);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MG"),
            "the MetalGarurumon stays in hand (Q2743)"
        );
    }

    // Inherited [When Attacking]: while the carrier's TOP is named [Omnimon], trash the opponent's
    // top security card.
    #[test]
    fn inherited_omnimon_trashes_security_top() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // Omnimon on top, WarGreymon buried (the inherited box's carrier).
        g.players[0].battle.push(inst(1, &["BT17-015", "T-OMNI"]));
        // Attack a SUSPENDED opponent Digimon (not the player) so the [When Attacking] trigger fires
        // WITHOUT a security check also consuming a card — isolating the inherited trash to 1.
        let mut foe = inst(10, &["T-OS"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec![SecCard::down("T-OS".into()), SecCard::down("T-OS".into())];
        let before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            before - 1,
            "the [Omnimon] carrier trashed 1 opp security"
        );
    }
}
