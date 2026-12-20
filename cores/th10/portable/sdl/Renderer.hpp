#pragma once
#include <SDL.h>
#include "GraphicsState.hpp"
#include <GLES3/gl3.h>
#include <array>
#include <cstdint>
#include <map>
#include <vector>
#include <string>

// Semantic GLES renderer shared by the two games. Matrices and vertices stay
// in C++; only resource decoding knows the original file format codes.
namespace touhou::sdl {
using u32=uint32_t;using i32=int32_t;using u8=uint8_t;
using namespace touhou::graphics;
struct Surface {u32 handle=0,width=0,height=0;PixelFormat format=PixelFormat::Bgra8;u32 pitch=0;u8* data=nullptr;u32 size=0,version=0;};
struct Viewport {u32 x=0,y=0,width=640,height=480;float min=0,max=1;};
struct Statistics {u32 calls=0,batches=0,uploadBytes=0,readBytes=0,frames=0,presentations=0,bufferReplacements=0,bufferSubUpdates=0,vertexUploadBytes=0,directBytes=0,copiedBytes=0,layoutSetups=0,textureBinds=0,framebufferBinds=0,programCompiles=0,genericBatches=0,resamples=0;u32 copies=0,reads=0;u32 uniformCalls=0,drawCalls=0,bufferCalls=0,programSwitches=0,vaoSwitches=0,texParamCalls=0;};
struct State {
    PipelineState pipeline{};
    std::array<std::array<float,16>,4> matrix{};
    Viewport viewport{};u32 texture=0,target=0,depth=0,stride=0;VertexAttributes layout{};
    State();
};
class Renderer : public StateCommands {
public:
    using Resolve=Surface(*)(void*,u32);
    Statistics stats{};State state{};bool defer=false;
    Renderer(int version,Resolve,void*);~Renderer();
    const char* title=nullptr; // Switch port: window title
    bool initialize();void flush();void discard();bool commit();
    PipelineState& pipeline() override { return state.pipeline; }
    void transform(MatrixKind,const void*);void viewport(const Viewport&);
    void draw(Topology primitive,u32 count,const void*,u32 stride,const void* indices=nullptr,IndexType indexFormat=IndexType::UInt16);
    void draw_batch(u32 count,const void*,u32 stride);
    void clear(u32 flags,u32 color,float depth,u32 stencil,const i32* rects=nullptr,u32 count=0);
    void copy(u32 source,const i32* rect,u32 target,const i32* point);
    bool resample(u32,const i32*,u32,const i32*,const float*,u32,u32);
    void read(u32);void release(u32);void present(u32);void prepare(u32);
    // false = upload and draw every batch immediately (the pre-1.1.0a behaviour),
    // useful for A/B runs when the deferred path misbehaves.
    void defer_draws(bool on){deferring=on;}
    const char* error()const{return failure.c_str();}
    // Live resource counts: a leak in the renderer shows up here first.
    u32 surface_count()const{return u32(surfaces.size());}
    u32 depth_count()const{return u32(depths.size());}
    u32 program_count()const{return u32(programs.size());}
    u32 layout_count()const{return u32(layouts.size());}
    u32 arena_bytes()const{return u32(arena.size());}
    // Switch port: 4:3 picture rectangle inside the drawable (pillarboxed),
    // updated on every present. Used to map touch input back to 640x480.
    struct Picture {int x=0,y=0,width=640,height=480,drawable_width=640,drawable_height=480;} picture{};
    SDL_Window* sdl_window()const{return window;}
    int version;Resolve resolve;void* owner;
private:
    struct GPU {GLuint texture=0,framebuffer=0;u32 version=~0u;bool rendered=false;GLuint attached=~0u;std::array<GLint,4> sampler{};};
    struct Depth {GLuint buffer=0;bool stencil=false;};
    struct Uniform {GLint location=-1;std::array<float,64> value{};int count=-1;};
    struct Program {GLuint id=0;std::array<Uniform,28> uniforms{};};
    struct Stream {GLuint id=0;u32 size=0,used=0,frame=~0u;};
    SDL_Window* window=nullptr;SDL_GLContext context=nullptr;
    std::map<u32,GPU> surfaces;std::map<u32,Depth> depths;std::map<std::array<u32,10>,Program> programs;
    GLuint vertex=0,currentProgram=0,boundTexture=~0u,readFramebuffer=~0u,drawFramebuffer=~0u;
    std::map<std::array<u32,6>,GLuint> layouts;GLuint currentLayout=0;
    GLuint resampleProgram=0,resampleVao=0,weightTexture=0;
    Program generic{};bool warming=true,buildingGeneric=false;Program* program=nullptr;
    Stream vertices{},indices{},instances{};State batchState{};    std::vector<u8> batchBytes,quad,worlds,pixels;u32 quadBytes=0;bool batching=false,instancing=false;
    // Deferred draw queue: one arena holds every vertex/instance blob of a frame,
    // so the frame is uploaded with a single glBufferData instead of one
    // glBufferSubData (plus one bind) per batch. Commands keep their State copy
    // and replay in submission order, so layering is unchanged.
    struct Command {State state;Topology primitive=Topology::Triangles;u32 vertexOffset=0,vertexBytes=0,vertexCount=0,instanceOffset=0,instanceBytes=0;bool instanced=false;};
    std::vector<u8> arena;std::vector<Command> commands;bool deferring=true;
    u32 append_arena(const void*,u32);
    void execute();void issue_now(const State&,Topology,u32,const void*,u32,const void*,IndexType,const void*,u32,u32,u32,bool);
    u32 batchCount=0,pending=0;std::string failure;
    GPU& surface(u32);GPU& target(u32,u32);void issue(const State&,Topology,u32,const void*,u32,const void*,IndexType,const void*,u32);
    void bind_texture(GLuint);void bind_framebuffer(GLenum,GLuint);
    void select(const State&);void uniform(int,int,const float*);void integer(int,int);
    u32 upload(Stream&,GLenum,const void*,u32,u32);
};
Renderer* current();void set_current(Renderer*);
}

