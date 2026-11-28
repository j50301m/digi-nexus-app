//! ST19-14 Arisa Kinosaki（城之崎有紗） — Yellow Tamer, play cost 4, [LIBERATOR].
//! Effect: [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!         [Your Turn] When effects play any of your Tokens or [Puppet] trait Digimon, by suspending
//!         this Tamer, 1 of those Digimon gains ＜Rush＞ for the turn. (This Digimon can attack the
//!         turn it was played.)
//! Security: [Security] Play this card without paying the cost.
//!
//! References: §15-7, §6-2-1-1.

use crate::card_query::catalog::st19_14 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::st19_14::PLAYED_RUSH_PICK;

use crate::decision::prompt::catalog::st19_14::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // §6-2-1-1 turn-player-only emit already scopes "your turn"; gate on "2 or fewer memory".
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_played_by_effect_trigger(ctx: &Ctx) -> bool {
    ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // [Your Turn] + "your" Token/[Puppet] Digimon (the broadcast event isn't turn-scoped itself).
        if ctx.game.turn() != ctx.controller || *player != ctx.controller {
            return false;
        }
        let is_token_or_puppet =
            top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| {
                d.is_token() || crate::card_query::catalog::st19_14::TRAIT_EXACT_PUPPET.matches(&d)
            });
        if !is_token_or_puppet {
            return false;
        }
        true
    })
}

const ON_PLAYED_BY_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if it is already suspended.
        let tamer_suspended = is_suspended(ctx.game, me);
        if tamer_suspended {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let subjects: Vec<Iid> = ctx
                .event
                .effect_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && (ctx.registry.get(&play.card).is_some_and(|d| d.is_token())
                            || play.facts.as_ref().is_some_and(|facts| {
                                facts.matches_trait(&query::TRAIT_EXACT_PUPPET)
                            }))
                })
                .map(|play| play.iid.clone())
                .collect();

            let selected = pick_one_surviving_member(ctx, subjects, &PLAYED_RUSH_PICK)?;

            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: selected.into_iter().collect(),
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST19-14",
    name: "城之崎有紗",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When effects play any of your Tokens or [Puppet] trait Digimon, by suspending this Tamer, 1 of those Digimon gains ＜Rush＞ for the turn. (This Digimon can attack the turn it was played.)",
                "【自分のターン】自分のトークンか特徴に「パペット型」を持つ自分のデジモンが効果で登場したとき、このテイマーをレストさせることで、ターン終了まで、そのデジモン1体は≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
                "【我方回合】我方指示物或我方擁有「玩偶型」特徵的數碼寶貝因效果登場時，使此馴獸師休息，在回合結束前，其中1隻數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
                "【我方的回合】当我方的替代卡或我方拥有“玩偶型”特征的数码宝贝通过效果登场时，可将此驯兽师转换为休息状态，直到回合结束为止，其中的1只数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedByEffect,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_played_by_effect_trigger)),
                stages: &ON_PLAYED_BY_EFFECT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    use crate::cards::card_st19_familiar::CARD as FAMILIAR;

    // A card that plays a [Familiar] Token by effect (mirrors Cendrillmon's [When Digivolving]).
    fn make_token(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::CreateToken {
                player: ctx.controller,
                token: "ST19-Familiar".to_string(),
                count: 1,
            },
        ]))
    }
    static MAKER: CardDef = CardDef {
        number: "T-MK",
        name: "Maker",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| make_token(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: with ≤2 memory, set it to 3 (mirrors the ST16-14 unsuspend-phase test).
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 2;
        g.memory = 1; // p0's POV: 1 (≤2) → set to 3
        g.players[0].battle = vec![inst(1, &["ST19-14"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "≤2 memory set to 3 at start of your turn"
        );
    }

    // [Your Turn] WhenPlayedByEffect: an effect plays a [Familiar] Token; by suspending Arisa, the
    // token gains ＜Rush＞ for the turn.
    #[test]
    fn grants_rush_when_effect_plays_your_token() {
        let reg = Registry::new(vec![&CARD, &MAKER, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST19-14"])];
        g.players[0].hand = vec!["T-MK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend Arisa
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The token (the new instance, iid >= 10) gained ＜Rush＞.
        let token = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("ST19-Familiar"))
            .expect("token on the field");
        assert!(
            has_keyword(c, &reg, token.iid, Property::Rush),
            "the played token gained ＜Rush＞"
        );
        // Arisa is suspended (the cost was paid).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Arisa")
                .suspended,
            "Arisa was suspended as the cost"
        );
    }

    // box #2 [Security]: a checked Arisa Kinosaki plays herself to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        // A plain attacker for the opponent's side.
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FAMILIAR, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 50;
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        g.players[0].security = vec!["ST19-14".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST19-14")),
            "the Tamer played itself from security"
        );
        assert_eq!(c.memory, -3, "played without paying the cost");
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
