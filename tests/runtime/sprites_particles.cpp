#include <cassert>
#include <cstdio>
#include "../../runtime/particles.hpp"
#include "actor_scene_fixture.hpp"
using namespace epok;
static void animator_events(){
    const SpriteFrame frames[]={{{0,0,16,16},0.1,1},{{16,0,16,16},0.2,2},{{32,0,16,16},0.1,3}};
    const SpriteClip clips[]={{frames,3,false,"Once"},{frames,3,true,"Loop"}};
    SpriteAnimator a;a.enabled=true;a.clips=clips;a.clip_count=2;Sprite sprite;
    assert(a.play(0));uint16_t event=0;assert(a.poll_event(event)&&event==1);
    a.advance(0.35,sprite);assert(a.frame==2&&sprite.region[0]==32);assert(a.poll_event(event)&&event==2);assert(a.poll_event(event)&&event==3);assert(!a.poll_event(event));
    a.advance(0.1,sprite);assert(!a.playing&&a.take_completion());assert(!a.take_completion());assert(a.frame==2);
    assert(a.play(1));a.advance(0.45,sprite);assert(a.frame==0&&a.playing);assert(!a.take_completion());
    a.pause();a.advance(0.2,sprite);assert(a.frame==0);a.resume();a.advance(0.2,sprite);assert(a.frame==1);
    assert(!a.play(20));assert(a.clip==1);
    // Slow frames preserve FIFO events up to an explicit bounded limit.
    a.play(1);for(int i=0;i<30;++i)a.advance(0.1,sprite);assert(a.event_count==16&&a.dropped_events>0);
}
static void particle_limits_and_reuse(){
    test_reset_scene();auto& objects=entities;std::array<Affine<Fixed>,4> world{};
    for(size_t i=0;i<objects.size();++i){world[i]=Affine<Fixed>::identity();auto& e=objects[i].particle_emitter;e.enabled=true;e.continuous=false;e.max_particles=128;e.burst_count=128;e.seed=17;e.lifetime=0.2;e.spread[0]=e.spread[1]=e.spread[2]=0.0;}
    ParticlePool pool;pool.clear();pool.advance(objects,world,4,0.05);assert(particle_stats.alive==256);assert(particle_stats.dropped==256);
    auto velocity=pool.particles[0].velocity[1].raw();assert(velocity==4096);
    for(int i=0;i<5;++i)pool.advance(objects,world,4,0.05);assert(particle_stats.alive==0);
    objects[0].particle_emitter.burst(7);pool.advance(objects,world,4,0.05);assert(particle_stats.alive==7);
    const auto previous_owner=pool.particles[0].owner;
    test_invalidate(0);test_restore(0);assert(!previous_owner.valid());
    pool.advance(objects,world,4,0.05);assert(particle_stats.alive==0); // reused owner cannot inherit old particles
    objects[0].particle_emitter.enabled=true;test_set_active(0,false);objects[0].particle_emitter.burst(7);pool.advance(objects,world,4,0.05);assert(particle_stats.alive==0);
}
static void world_local_and_interpolation(){
    test_reset_scene();auto& objects=entities;std::array<Affine<Fixed>,4> world{};
    for(int i=0;i<2;++i){world[i]=Affine<Fixed>::identity();world[i].values[0][3]=5.0;auto& e=objects[i].particle_emitter;e.enabled=true;e.continuous=false;e.burst_count=1;e.lifetime=1.0;e.local_space=i==1;e.start_size=1.0;e.end_size=0.0;e.sprite.size[0]=e.sprite.size[1]=1.0;e.spread[0]=e.spread[1]=e.spread[2]=0.0;}
    ParticlePool pool;pool.clear();pool.advance(objects,world,2,0.05);assert(pool.particles[0].position[0].raw()==5*4096);assert(pool.particles[1].position[0].raw()==0);
    world[0].values[0][3]=world[1].values[0][3]=10.0;
    for(int i=0;i<5;++i)pool.advance(objects,world,2,0.1);
    int draws=0;pool.each(world,2,[&](size_t owner,const Sprite& sprite,const Affine<Fixed>& matrix){assert(sprite.size[0].raw()>2000&&sprite.size[0].raw()<2100);assert(matrix.values[0][3].raw()==int(owner==0?5:10)*4096);++draws;});assert(draws==2);
    pool.remove_owner(1);assert(particle_stats.alive==1);pool.clear();assert(particle_stats.alive==0);
}
static void translated_basis_preserves_q12_composition(){
    for(int sample=0;sample<32;++sample){
        auto parent=Affine<Fixed>::identity(),local=Affine<Fixed>::identity();
        Fixed offset[3];
        for(int r=0;r<3;++r){
            offset[r]=Fixed((sample-16)*(r+1)*173,Fixed::RAW);local.values[r][3]=offset[r];
            for(int c=0;c<4;++c)parent.values[r][c]=Fixed((sample-11)*(r+2)*(c+1)*71,Fixed::RAW);
        }
        const auto expected=parent.compose(local),actual=parent.translated(offset);
        for(int r=0;r<3;++r)for(int c=0;c<4;++c)assert(actual.values[r][c].raw()==expected.values[r][c].raw());
    }
}
static void manual_bursts_honor_seed(){
    test_reset_scene();auto& objects=entities;std::array<Affine<Fixed>,4> world{};
    for(int i=0;i<2;++i){world[i]=Affine<Fixed>::identity();auto& e=objects[i].particle_emitter;e.enabled=true;e.playing=false;e.seed=uint32_t(17+i);e.spread[0]=1.0;e.burst(1);}
    ParticlePool pool;pool.clear();pool.advance(objects,world,2,0.05);assert(pool.particles[0].velocity[0].raw()!=pool.particles[1].velocity[0].raw());
    assert(objects[0].particle_emitter.seeded&&objects[1].particle_emitter.seeded);
}
static void wrapped_uv_and_fog(){
    const UvVertex input[]={{{0,0,4096},{255,0,0},{0,0}},{{4096,0,4096},{0,255,0},{4096,0}},{{0,4096,4096},{0,0,255},{0,4096}}};
    for(int sign=-1;sign<=1;sign+=2){int32_t speed[]={sign*1024,sign*1638};int64_t area=0;int count=0;
        scroll_triangle(input,speed,60,[&](const UvVertex& a,const UvVertex& b,const UvVertex& c){for(const auto* p:{&a,&b,&c})for(int axis=0;axis<2;++axis)assert(p->uv[axis]>=0&&p->uv[axis]<=4096);int64_t triangle=int64_t(b.camera[0]-a.camera[0])*(c.camera[1]-a.camera[1])-int64_t(b.camera[1]-a.camera[1])*(c.camera[0]-a.camera[0]);area+=triangle<0?-triangle:triangle;++count;});
        assert(area>4096ll*4096-16384&&area<4096ll*4096+16384);assert(count<=10);
    }
    struct Color{uint8_t r,g,b;};fog_environment={true,2*4096,10*4096,{255,0,0}};auto color=fog_color(Color{0,100,200},6*4096);assert(color.r==128&&color.g==50&&color.b==100);fog_environment={};
}
static void uv_offsets_and_rate_changes(){
    // Default phase reproduces the original clock-locked offset exactly.
    for(int32_t speed:{-16384,-4097,-1638,-7,0,5,491,1024,16384})for(uint32_t ticks:{0u,1u,59u,60u,61u,12345u,245759u,245760u,245761u,1000000u}){
        int32_t expected=int32_t(int64_t(speed)*(ticks%245760)/60%4096);if(expected<0)expected+=4096;
        assert(uv_scroll_offset(speed,ticks,0,0)==expected);
        Material material{};material.uv_scroll[0]=speed;assert(UvPhase{}.offset(material,ticks,0)==expected);
    }
    // A rate change keeps the texture where it is (to the Q12 unit) and then
    // advances at the new rate.
    Material material{};material.uv_scroll[0]=1024;material.uv_scroll[1]=-1638;UvPhase phase;
    const uint32_t change=12345;int32_t before[2];for(int axis=0;axis<2;++axis)before[axis]=phase.offset(material,change,axis);
    phase.hold(material,change);material.uv_scroll[0]=300;material.uv_scroll[1]=-5;
    for(int axis=0;axis<2;++axis){const int32_t delta=(phase.offset(material,change,axis)-before[axis]+4096)%4096;assert(delta==0||delta==4095);}
    assert(phase.offset(material,change+60,0)==(phase.offset(material,change,0)+300)%4096);
    // Holding every tick at a slow constant rate loses nothing.
    Material slow{};slow.uv_scroll[0]=7;UvPhase held;
    for(uint32_t tick=1;tick<=6000;++tick)held.hold(slow,tick);
    assert(held.offset(slow,6000,0)==uv_scroll_offset(7,6000,0,0)&&held.offset(slow,6000,0)==700);
    // A placed offset is exact, wraps, holds without scrolling and scrolls from there.
    Material still{};UvPhase placed;placed.place(1024,-1024,500);
    assert(placed.shifted()&&placed.offset(still,500,0)==1024&&placed.offset(still,500,1)==3072&&placed.offset(still,90000,0)==1024);
    Material moving{};moving.uv_scroll[0]=2048;assert(placed.offset(moving,500,0)==1024&&placed.offset(moving,560,0)==3072&&placed.offset(moving,620,0)==1024);
    placed.place(4096,0,700);assert(!placed.shifted()&&placed.offset(still,701,0)==0);
    // A fixed offset with no scroll still splits at the wrap and covers the face once.
    const UvVertex input[]={{{0,0,4096},{255,0,0},{0,0}},{{4096,0,4096},{0,255,0},{4096,0}},{{0,4096,4096},{0,0,255},{0,4096}}};
    const int32_t offset[2]={2048,1024};int64_t area=0;int count=0;
    wrap_uv_triangle(input,offset,[&](const UvVertex& a,const UvVertex& b,const UvVertex& c){for(const auto* p:{&a,&b,&c})for(int axis=0;axis<2;++axis)assert(p->uv[axis]>=0&&p->uv[axis]<=4096);int64_t triangle=int64_t(b.camera[0]-a.camera[0])*(c.camera[1]-a.camera[1])-int64_t(b.camera[1]-a.camera[1])*(c.camera[0]-a.camera[0]);area+=triangle<0?-triangle:triangle;++count;});
    assert(area>4096ll*4096-16384&&area<4096ll*4096+16384);assert(count>1&&count<=10);
}
int main(){animator_events();particle_limits_and_reuse();world_local_and_interpolation();translated_basis_preserves_q12_composition();manual_bursts_honor_seed();wrapped_uv_and_fog();uv_offsets_and_rate_changes();std::puts("Runtime sprite events, particle pools, UV seams, UV offsets and fog tests passed.");}
