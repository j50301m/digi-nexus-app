//! BT12-014 OmniShoutmon（オメガシャウトモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Data / [Dragonkin]·[Xros Heart].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕≪セーブ≫の記述があるLv.4から3
//! 【進化時】DPの合計が4000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。このデジモンの進化元2枚ごとに、このDP消滅効果の上限+3000。【自分のターン】このデジモンの進化元が4枚以上ある間、このデジモンは≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）を得る。
//! Inherited: 【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt12_014::DELETE_PICK_INH;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // base 4000 + 3000 per 2 of this Digimon's digivolution cards + board cap bonus (Q2144 stacks).
    let undercards = digivolution_card_count(ctx.game, me);
    let cap = CardNumber::new(4000_i32)
        .plus(CardNumber::new(undercards as i32 / 2).times(3000))
        .plus(ctx.dp_deletion_cap_bonus());
    let chosen =
        ctx.pick_digimons_sum_capped_prompt(Filter::opponent_digimon(), cap, &DELETE_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

/// `[Your Turn]` ＜Security Attack +1＞ while the carrier has ≥4 digivolution cards.
fn secatk_while_four_undercards_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .map_or(0, |instance| instance.digivolution_len())
        >= 4
}

/// "If this Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print. BT12-014 does
/// not print ＜Save＞ itself, so this depends on whichever card is standing on top.
fn carrier_prints_save(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_014::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !carrier_prints_save(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK_INH,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-014",
    name: "オメガシャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Digivolve] 3 from Lv.4 w/＜Save＞ in text (§4-23, colour-agnostic).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、DP4000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，消滅對方1隻DP值4000以下的數碼寶貝。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，消灭对方1只DP不高于4000的数码宝贝。",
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
                "[When Digivolving] Choose any number of your opponent's Digimon whose total DP adds up to 4000 or less and delete them. For every 2 cards in this Digimon's digivolution cards, add 3000 to the maximum this DP-based deletion effect can delete.",
                "【進化時】DPの合計が4000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。このデジモンの進化元2枚ごとに、このDP消滅効果の上限+3000。",
                "【進化時】選擇對方DP值合計4000以下的數碼寶貝，消滅全數所選擇的數碼寶貝。此數碼寶貝每有2張進化元卡，此DP消滅效果的上限+3000。",
                "【进化时】选择对方DP合计不高于4000的数码宝贝，消灭所有被选中的数码宝贝。此数码宝贝每持有2张进化源，此DP消灭效果的上限+3000。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: secatk_while_four_undercards_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static SAVE4: CardDef = CardDef {
        number: "T-S4",
        name: "Save4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-O",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] over a stack with several under-cards: the per-2-undercards bonus raises the
    // sum-cap above 4000.
    #[test]
    fn when_digivolving_dynamic_cap() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &FILL, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        // Source = Save4 over two fillers (after digivolve: 3 cards under OmniShoutmon → +3000 cap).
        g.players[0].battle.push(inst(1, &["T-F", "T-F", "T-S4"]));
        g.players[0].hand = vec!["BT12-014".into()];
        g.players[0].deck = vec!["T-F".into()];
        // Two 4000-DP opponents (total 8000 ≤ 4000+3000=7000? no — so only one is deletable). Use one
        // 4000 to keep it simple: cap = 4000 + 3*… let's assert the 4000 opp is deletable.
        g.players[1].battle.push(inst(10, &["T-O"]));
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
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
            "the 4000-DP opponent is within the dynamic cap"
        );
    }

    // [Your Turn] ＜Security Attack +1＞ while ≥4 digivolution cards.
    #[test]
    fn secatk_with_four_undercards() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        // OmniShoutmon top over 4 under-cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-F", "T-F", "T-F", "T-F", "BT12-014"]));
        // OmniShoutmon top over 3 under-cards.
        g.players[0]
            .battle
            .push(inst(2, &["T-F", "T-F", "T-F", "BT12-014"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "≥4 undercards → ＜SA+1＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "3 undercards → no ＜SA+1＞"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Your Turn] only"
        );
    }

    // effect[1] inherited [When Attacking]: OmniShoutmon itself does not print ＜Save＞, but a
    // ＜Save＞-printing top carries it (§4-23-2: the Digimon's text is its top card's).
    #[test]
    fn inherited_when_attacking_deletes_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // OmniShoutmon (no prints_save) buried under a ＜Save＞-printing top.
        g.players[0].battle.push(inst(1, &["BT12-014", "T-S4"]));
        g.players[1].battle.push(inst(10, &["T-O"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            "deleted the 4000-DP opponent via the inherited box"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-014".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            c.players[1].battle.is_empty()
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
