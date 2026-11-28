//! BT22-026 MetalGarurumon（メタルガルルモン） — Digimon / Blue / Lv.6 / DP 12000 / play 12 / Mega / Data / [Cyborg]·[CS].
//! Digivolve: Blue/Red Lv.5: Cost 4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name or w/[CS] trait: Cost 3
//!   {Hand} [Main] If you have [Nokia Shiramine], 1 of your [Gabumon] digivolves into this card for a
//!     digivolution cost of 6, ignoring digivolution requirements.
//!   [When Digivolving] Activate 1 of the effects below:
//!     ・1 of your [Agumon] may digivolve into [WarGreymon] in the hand, ignoring digivolution
//!       requirements and without paying the cost.
//!     ・Return 1 of your opponent's Digimon with the lowest level to the hand.
//! [Inherited] [When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, it unsuspends.
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt22_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_026::AGUMON_PICK;
use crate::decision::prompt::catalog::bt22_026::GABUMON_PICK;
use crate::decision::prompt::catalog::bt22_026::MODE_AGUMON;
use crate::decision::prompt::catalog::bt22_026::MODE_PROMPT;
use crate::decision::prompt::catalog::bt22_026::MODE_RETURN_HAND;
use crate::decision::prompt::catalog::bt22_026::RETURN_HAND_PICK;
use crate::decision::prompt::catalog::bt22_026::WARGREYMON_PICK;

/// The controller's battle-area Digimon whose top is named exactly `name` (alias-aware).
fn named_field_digimon(ctx: &Ctx, name: &crate::NameRef) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.matches_name(name))
        })
        .collect()
}

/// `{Hand}[Main]` gate: control a [Nokia Shiramine] AND a field [Gabumon].
fn hand_main_available(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::NAME_EXACT_1)
    }) && !hand_main_sources(ctx).is_empty()
}

fn hand_main_sources(ctx: &Ctx) -> Vec<Iid> {
    let Some(index) = ctx.activating_hand_idx() else {
        return Vec::new();
    };
    named_field_digimon(ctx, &crate::card_query::catalog::bt22_026::NAME_EXACT_2)
        .into_iter()
        .filter(|host| {
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt22_026::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|_| true,
            )
            .contains(&index)
        })
        .collect()
}

fn hand_main(ctx: &Ctx) -> RunResult {
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    let gabumons = hand_main_sources(ctx);
    if gabumons.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(gabumons, 1, 1, &GABUMON_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::Specified(6),
        requirements: crate::effect_evolution::catalog::bt22_026::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

/// Mode A: optionally digivolve a field [Agumon] INTO a [WarGreymon] in hand (free, ignore reqs).
fn mode_agumon_to_wargreymon(ctx: &Ctx) -> RunResult {
    let agumons: Vec<_> =
        named_field_digimon(ctx, &crate::card_query::catalog::bt22_026::NAME_EXACT_3)
            .into_iter()
            .filter(|host| {
                !ctx.effect_digivolve_candidates(
                    host,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::bt22_026::IGNORE_ALL.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &|d| query::NAME_EXACT_WARGREYMON.matches(&d),
                )
                .is_empty()
            })
            .collect();
    // "may" — optional pick of the source Agumon; declining does nothing.
    let Some(target) = ctx
        .pick_from_iids_prompt(agumons, 0, 1, &AGUMON_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    // Pick the exact [WarGreymon] hand card to digivolve into (mandatory once the source is chosen).
    let cands = ctx.effect_digivolve_candidates(
        &target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt22_026::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_WARGREYMON.matches(&d),
    );
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &WARGREYMON_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let hand_index = cands[pos];
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::bt22_026::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

/// Mode B: return 1 opponent lowest-level Digimon to the hand.
fn mode_return_lowest_to_hand(ctx: &Ctx) -> RunResult {
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    let lvl = min_level;
    if !lvl.exists() {
        return Ok(Outcome::Nothing);
    };
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(lvl).max_level(lvl),
        false,
        &RETURN_HAND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: t }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if ctx.pick_mode_prompt(&[&MODE_AGUMON, &MODE_RETURN_HAND], &MODE_PROMPT)? == 0 {
        mode_agumon_to_wargreymon(ctx)
    } else {
        mode_return_lowest_to_hand(ctx)
    }
}

/// Inherited `[When Attacking][Once Per Turn]`: if the carrier's name contains [Omnimon], it unsuspends.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_OMNIMON))
    {
        return Ok(Outcome::Nothing); // "If this Digimon has [Omnimon] in its name"
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-026",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // DB "Blue/Red Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "Lv.5 w/[Garurumon] in name OR w/[CS] trait: Cost 3".
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, it unsuspends.",
                "【アタック時】[ターンに1回]このデジモンが名称に「オメガモン」を含むなら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「奧米加獸」，將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“奥米加兽”，则将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Nokia Shiramine], 1 of your [Gabumon] digivolves into this card for a digivolution cost of 6, ignoring digivolution requirements.",
                "{手札}【メイン】自分の「白峰ノキア」がいるなら、自分の「ガブモン」1体をこのカードに進化条件を無視して進化コスト6で進化する。",
                "｛手牌｝【主要】若場上存在我方的「白峰諾奇雅」，我方1隻「加布獸」可無視進化條件耗費進化消耗值6進化成這張卡片。",
                "{手牌}【主要】若我方的场上存在“白峰乃树爱”，则将我方的1只“加布兽”无视进化条件且支付6费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Activate 1 of the effects below:・1 of your [Agumon] may digivolve into [WarGreymon] in the hand, ignoring digivolution requirements and without paying the cost.・Return 1 of your opponent's Digimon with the lowest level to the hand.",
                "【進化時】以下の効果から1つを発揮する。・自分の「アグモン」1体を手札の「ウォーグレイモン」に進化条件を無視してコストを支払わずに進化できる。・最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【進化時】發揮以下其中1種効果。・我方1隻「亞古獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「戰鬥暴龍獸」。・將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【进化时】发动以下的1个效果。\n·可以将我方1只“亚古兽”无视进化条件且不支付费用进化成手牌中的“战斗暴龙兽”。\n·将对方1只Lv.数值最低的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hand_main_available)),
            run: |ctx| hand_main(ctx),
        }),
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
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
    use crate::legal_actions;

    static NOKIA: CardDef = CardDef {
        number: "T-NOK",
        name: "白峰ノキア",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GABUMON: CardDef = CardDef {
        number: "T-GAB",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain blue Lv.5 source: matches ONLY the printed blue Lv.5 cost-4 line (no CS / [Garurumon]
    // name ⇒ no cost-3 line ⇒ a single forced line, no in-test cost/line choice).
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static OMNI_TOP: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static WEAK_SEC: CardDef = CardDef {
        number: "T-WSEC",
        name: "Weaksecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [When Attacking][Once Per Turn] (effect index 2): with "Omnimon" in the
    // instance's effective name, attacking mandatorily unsuspends this Digimon.
    #[test]
    fn inherited_when_attacking_unsuspends_if_omnimon() {
        let reg = Registry::new(vec![&CARD, &OMNI_TOP, &WEAK_SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-026", "T-OMNI"])); // buried under the Omnimon-named top
        g.players[1].security = vec!["T-WSEC".into()]; // weaker than the attacker — it survives
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            host.is_some_and(|i| !i.suspended),
            "the [Omnimon]-named attacker unsuspended mandatorily"
        );
    }

    // {Hand}[Main] legal only with a [Nokia Shiramine] + a field [Gabumon]; digivolves Gabumon → this for 6.
    #[test]
    fn hand_main_digivolves_gabumon() {
        let reg = Registry::new(vec![&CARD, &NOKIA, &GABUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAB"])); // a field Gabumon
        g.players[0].battle.push(inst(2, &["T-NOK"])); // Nokia Shiramine
        g.players[0].hand = vec!["BT22-026".into()];
        g.players[0].deck = vec!["T-GAB".into()]; // §8-1-3 draw
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "{{Hand}}[Main] legal with Nokia + a Gabumon"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Gabumon still there");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT22-026"),
            "digivolved into MetalGarurumon"
        );
    }

    // {Hand}[Main] NOT legal without a Nokia Shiramine.
    #[test]
    fn hand_main_needs_nokia() {
        let reg = Registry::new(vec![&CARD, &GABUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAB"]));
        g.players[0].hand = vec!["BT22-026".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no Nokia ⇒ not legal"
        );
    }

    // [When Digivolving] mode B (only mode): return the opponent's lowest-level Digimon to the hand.
    #[test]
    fn when_digivolving_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // blue Lv.5 [CS] source
        g.players[0].hand = vec!["BT22-026".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-O3"),
            "returned to the hand"
        );
    }
}
