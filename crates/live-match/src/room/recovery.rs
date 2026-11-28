use super::*;

const RECOVERY_INDEX: &str = "dm:rooms:service-recovery";
const REJOIN_MS: u64 = 5 * 60 * 1000;

impl RedisRoomStore {
    pub async fn rooms_for_recovery(&self) -> Result<Vec<Room>, StoreError> {
        let mut conn = self.conn.clone();
        let mut cursor = 0;
        let mut rooms = HashMap::new();
        loop {
            let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg("dm:room:*")
                .arg("TYPE")
                .arg("hash")
                .arg("COUNT")
                .arg(128)
                .query_async(&mut conn)
                .await
                .map_err(be)?;
            for key in keys {
                let id = key.strip_prefix("dm:room:").expect("matched room key");
                if let Some(room) = self.read_room(id).await?
                    && (matches!(
                        room.phase,
                        RoomPhase::InGame | RoomPhase::Starting | RoomPhase::Recovering
                    ) || room.pending_winner.is_some())
                {
                    rooms.insert(id.to_owned(), room);
                }
            }
            if next == 0 {
                return Ok(rooms.into_values().collect());
            }
            cursor = next;
        }
    }

    /// The prior service is stopped while the restored rooms are staged.
    pub async fn stage_service_recovery(
        &self,
        room: &Room,
        phase: RoomPhase,
    ) -> Result<(), StoreError> {
        let stage = r"
local status=redis.call('HGET',KEYS[1],'status')
if status~=ARGV[1] then return 0 end
if (redis.call('HGET',KEYS[1],'match_id') or '')~=ARGV[2] then return 0 end
for i=2,3 do
 local typ=redis.call('TYPE',KEYS[i]).ok
 if typ~='none' and typ~='zset' then return redis.error_reply('invalid room index') end
end
local rev=redis.call('HGET',KEYS[1],'revision') or '0'
if (rev~='0' and not string.match(rev,'^[1-9]%d*$')) or tonumber(rev)>=9007199254740991 then return redis.error_reply('invalid room revision') end
if not redis.acl_check_cmd('HSET',KEYS[1],'status',ARGV[3])
 or not redis.acl_check_cmd('HDEL',KEYS[1],'pending_winner','seat0_dc_deadline','seat1_dc_deadline','recovery_deadline')
 or not redis.acl_check_cmd('HINCRBY',KEYS[1],'revision','1')
 or not redis.acl_check_cmd('ZREM',KEYS[2],ARGV[4])
 or not redis.acl_check_cmd('ZREM',KEYS[3],ARGV[4])
 or not redis.acl_check_cmd('ZADD',KEYS[3],ARGV[5],ARGV[4])
 or not redis.acl_check_cmd('PERSIST',KEYS[1])
 or not redis.acl_check_cmd('EXPIRE',KEYS[1],ARGV[6])
then return redis.error_reply('service recovery write unavailable') end
redis.call('HSET',KEYS[1],'status',ARGV[3])
redis.call('HDEL',KEYS[1],'pending_winner','seat0_dc_deadline','seat1_dc_deadline','recovery_deadline')
redis.call('HINCRBY',KEYS[1],'revision',1)
redis.call('ZREM',KEYS[2],ARGV[4])
if ARGV[3]=='finished' then
 redis.call('ZREM',KEYS[3],ARGV[4])
 redis.call('EXPIRE',KEYS[1],ARGV[6])
else
 redis.call('ZADD',KEYS[3],ARGV[5],ARGV[4])
 redis.call('PERSIST',KEYS[1])
end
return 1
";
        let updated: i64 = redis::Script::new(stage)
            .key(room_key(&room.id))
            .key(DEADLINES_KEY)
            .key(RECOVERY_INDEX)
            .arg(room.phase.as_str())
            .arg(room.match_id.as_deref().unwrap_or_default())
            .arg(phase.as_str())
            .arg(&room.id)
            .arg(if phase == RoomPhase::Recovering {
                0
            } else {
                -1
            })
            .arg(IN_GAME_TTL.as_secs())
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        if updated != 1 {
            return Err(StoreError::Backend(
                "room changed during exclusive recovery".into(),
            ));
        }
        Ok(())
    }

    pub async fn open_recovery_windows(&self) -> Result<u64, StoreError> {
        let open = r"
local time=redis.call('TIME')
local deadline=time[1]*1000+math.floor(time[2]/1000)+tonumber(ARGV[1])
local ids=redis.call('ZRANGEBYSCORE',KEYS[1],0,0)
for _, id in ipairs(ids) do
 local key='dm:room:'..id
 if redis.call('HGET',key,'status')=='recovering' then
  redis.call('HSET',key,'recovery_deadline',deadline)
  redis.call('ZADD',KEYS[1],deadline,id)
 else
  redis.call('ZREM',KEYS[1],id)
 end
end
return deadline
";
        redis::Script::new(open)
            .key(RECOVERY_INDEX)
            .arg(REJOIN_MS)
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)
    }

    pub(super) async fn resume_recovery_window(
        &self,
        room: &Room,
    ) -> Result<Option<Room>, StoreError> {
        let id = &room.id;
        let [Some(host), Some(guest)] = &room.seats else {
            return Ok(None);
        };
        let resume = r"
if redis.call('HGET',KEYS[1],'status')~='recovering' then return 0 end
if redis.call('HGET',KEYS[1],'revision')~=ARGV[3] then return 0 end
if redis.call('GET',KEYS[3])~=ARGV[4] or redis.call('GET',KEYS[4])~=ARGV[5] then return 0 end
local deadline=tonumber(redis.call('HGET',KEYS[1],'recovery_deadline') or '0')
local time=redis.call('TIME')
if deadline<=time[1]*1000+math.floor(time[2]/1000) then return 0 end
local typ=redis.call('TYPE',KEYS[2]).ok
if typ~='none' and typ~='zset' then return redis.error_reply('invalid recovery index') end
if tonumber(ARGV[3])>=9007199254740991 then return redis.error_reply('invalid room revision') end
if not redis.acl_check_cmd('HSET',KEYS[1],'status','in_game')
 or not redis.acl_check_cmd('HDEL',KEYS[1],'recovery_deadline')
 or not redis.acl_check_cmd('HINCRBY',KEYS[1],'revision','1')
 or not redis.acl_check_cmd('ZREM',KEYS[2],ARGV[1])
 or not redis.acl_check_cmd('EXPIRE',KEYS[1],ARGV[2])
then return redis.error_reply('service recovery write unavailable') end
redis.call('HSET',KEYS[1],'status','in_game')
redis.call('HDEL',KEYS[1],'recovery_deadline')
redis.call('HINCRBY',KEYS[1],'revision',1)
redis.call('ZREM',KEYS[2],ARGV[1])
redis.call('EXPIRE',KEYS[1],ARGV[2])
return 1
";
        let resumed: i64 = redis::Script::new(resume)
            .key(room_key(id))
            .key(RECOVERY_INDEX)
            .key(presence_key(&host.token))
            .key(presence_key(&guest.token))
            .arg(id)
            .arg(IN_GAME_TTL.as_secs())
            .arg(room.revision)
            .arg(format!("{}:{id}", host.binding_version))
            .arg(format!("{}:{id}", guest.binding_version))
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        if resumed == 1 {
            self.read_room(id).await
        } else {
            Ok(None)
        }
    }

    pub(super) async fn claim_recovery_expiry(&self, now: u64) -> Result<Vec<Room>, StoreError> {
        let claim = r"
local ids=redis.call('ZRANGEBYSCORE',KEYS[1],'-inf',ARGV[1],'LIMIT',0,64)
local claimed={}
for _, id in ipairs(ids) do
 local key='dm:room:'..id
 local status=redis.call('HGET',key,'status')
 if status=='recovering' then
  local deadline=tonumber(redis.call('HGET',key,'recovery_deadline') or '0')
  if deadline>0 and deadline<=tonumber(ARGV[1]) then
   local rev=redis.call('HGET',key,'revision') or '0'
   if (rev~='0' and not string.match(rev,'^[1-9]%d*$')) or tonumber(rev)>=9007199254740991 then return redis.error_reply('invalid room revision') end
   if not redis.acl_check_cmd('HSET',key,'status','interrupted')
    or not redis.acl_check_cmd('HDEL',key,'recovery_deadline')
    or not redis.acl_check_cmd('HINCRBY',key,'revision','1')
    or not redis.acl_check_cmd('ZADD',KEYS[1],'-1',id)
   then return redis.error_reply('service recovery write unavailable') end
   redis.call('HSET',key,'status','interrupted')
   redis.call('HINCRBY',key,'revision',1)
   redis.call('HDEL',key,'recovery_deadline')
   redis.call('ZADD',KEYS[1],-1,id)
   table.insert(claimed,id)
  end
 elseif status=='interrupted' then
  table.insert(claimed,id)
 else
  redis.call('ZREM',KEYS[1],id)
 end
end
return claimed
";
        let ids: Vec<String> = redis::Script::new(claim)
            .key(RECOVERY_INDEX)
            .arg(now)
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        let mut rooms = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(room) = self.read_room(&id).await? {
                rooms.push(room);
            }
        }
        Ok(rooms)
    }

    pub(super) async fn acknowledge_interruption(&self, id: &str) -> Result<(), StoreError> {
        let _: () = redis::pipe()
            .atomic()
            .cmd("EXPIRE")
            .arg(room_key(id))
            .arg(IN_GAME_TTL.as_secs())
            .ignore()
            .cmd("ZREM")
            .arg(RECOVERY_INDEX)
            .arg(id)
            .ignore()
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        Ok(())
    }
}
