// NOTE: This code was ai assisted but not ai generated
import { useEffect, useState } from 'react';
import { useParams, Link } from 'react-router-dom';
import { FileText, GitCommit, Clock, User, X, AlertCircle, ChevronRight, ArrowLeft } from 'lucide-react';

//  types to match my rust outpts 
interface CommitEntry { hash: string; author: string; time: number; message: string; diff: string; }
interface FileEntry { path: string; content: string; }
interface RepoData { info: any; tree: FileEntry[]; commits: CommitEntry[]; }

export default function RepoView() {
  const { name } = useParams();
  const [data, setData] = useState<RepoData | null>(null);
  const [error, setError] = useState<string>('');
  const [loading, setLoading] = useState(true);
  const [selectedFile, setSelectedFile] = useState<FileEntry | null>(null);
  const [activeTab, setActiveTab] = useState<'files' | 'history'>('history'); // Default to history

  useEffect(() => {
    if (!name) return;
    
    setLoading(true);
    setError('');
    setSelectedFile(null); 
    
    // currently vite does the heavy liftin but gonna get cloudflare tunnel real soon :yay:

    fetch(`/api/json/${name}.json`) 
      .then(res => {
        if (!res.ok) throw new Error(`HTTP ${res.status}: ${res.statusText}`);
        return res.json();
      })
      .then(d => {
        setData(d);
        setLoading(false);
      })
      .catch(err => {
        console.error("Fetch Error:", err);
        setError(err.message);
        setLoading(false);
      });
  }, [name]);

  // ====================== the first loading section after clickin on repo and thts barely visible =========================== 
  if (loading) return <div className="p-8 text-gray-500 animate-pulse">loading repository...</div>;
  
  if (error) return (
    <div className="min-h-screen bg-white p-8 flex items-center justify-center">
      <div className="text-red-500 flex items-center gap-2 border border-red-200 p-4 rounded bg-red-50">
        <AlertCircle size={20} />
        <span>error: {error}</span>
        <Link to="/" className="ml-4 underline text-blue-600">go back</Link>
      </div>
    </div>
  );

  if (!data) return <div className="p-8">No data found.</div>;

//              +++++++++++++++++++++++++ main renderer starts here +++++++++++++++++++++++++++++++

  return (
    <div className="min-h-screen bg-white text-gray-900 font-sans flex flex-col md:flex-row">
      
      {/* sidebar for nav and tabs */}
      
      <aside className="w-full md:w-64 border-r border-gray-200 bg-gray-50 p-4 overflow-y-auto h-[calc(100vh-60px)] shrink-0">
        <div className="mb-6">
          <Link to="/" className="text-sm text-blue-600 hover:underline flex items-center gap-1 mb-2">
            <ArrowLeft size={13} /> all repos
          </Link>
          <h2 className="font-bold text-lg truncate">{data.info.name}</h2>
          <p className="text-xs text-gray-500 mt-1">{data.info.branch}</p>
        </div>
        
        <div className="flex gap-1 mb-4 bg-gray-200 p-1 rounded-md">
          <button 
            onClick={() => setActiveTab('files')}
            className={`flex-1 text-xs py-1 px-2 rounded transition-colors ${activeTab === 'files' ? 'bg-white shadow-sm font-semibold' : 'text-gray-500 hover:text-gray-700'}`}
          >
            files ({data.tree.length})
          </button>
        </div>

        {activeTab === 'files' ? (
          <ul className="space-y-1">
            {data.tree.map(file => (
              <li key={file.path}>
                <button 
                  onClick={() => setSelectedFile(file)}
                  className={`w-full text-left px-2 py-1.5 rounded text-sm truncate transition-colors flex items-center gap-2
                    ${selectedFile?.path === file.path 
                      ? 'bg-blue-100 text-blue-700 font-medium' 
                      : 'hover:bg-gray-200 text-gray-700'}`}
                >
                  <ChevronRight size={12} className={`${selectedFile?.path === file.path ? 'opacity-100' : 'opacity-0'} transition-opacity`} />
                  {file.path}
                </button>
              </li>
            ))}
          </ul>
        ) : (
           <div className="text-xs text-gray-400 italic mt-2">
             click `files` to browse code :3 <br/>
           </div>
        )}
      </aside>

     {/* main content portion  */}

      <main className="flex-1 p-6 overflow-y-auto h-[calc(100vh-60px)] relative">
        
        {selectedFile && (
          <div className="absolute inset-0 z-20 bg-black/50 backdrop-blur-sm flex items-start justify-center pt-10 p-4">
            <div className="bg-white w-full max-w-4xl rounded-lg shadow-2xl overflow-hidden flex flex-col max-h-[80vh]">
              
              <div className="flex items-center justify-between px-4 py-3 border-b bg-gray-50">
                <div className="flex items-center gap-2">
                   <FileText size={18} className="text-gray-500" />
                   <h2 className="font-mono text-sm font-bold text-gray-800 truncate">{selectedFile.path}</h2>
                </div>
                <button 
                  onClick={() => setSelectedFile(null)}
                  className="p-1 hover:bg-gray-200 rounded text-gray-500 hover:text-gray-800 transition-colors"
                >
                  <X size={35} />
                </button>
              </div>

              <div className="flex-1 overflow-auto bg-gray-900">
                <pre className="p-4 text-sm text-gray-100 font-mono leading-relaxed whitespace-pre-wrap break-all">
                  <code>{selectedFile.content || "(empty file)"}</code>
                </pre>
              </div>
              
              <div className="px-4 py-2 bg-gray-50 border-t text-xs text-gray-500">
                file truncated bec it was too long (only for files with more than 50 chars)
              </div>
            </div>
          </div>
        )}

        <section>
          <h2 className="text-lg font-semibold mb-4 flex items-center gap-2 sticky top-0 bg-white py-2 z-10">
            <GitCommit size={20} /> recent commits
          </h2>
          
          <div className="space-y-4">
            {data.commits.map(c => (
              <article key={c.hash} className="border rounded p-4 hover:border-blue-300 transition-colors bg-white shadow-sm">
                <div className="flex justify-between items-start mb-2">
                  <h3 className="font-medium text-gray-900 line-clamp-1 pr-4">{c.message}</h3>
                  <code className="text-xs bg-gray-100 px-1.5 py-0.5 rounded text-gray-600 font-mono shrink-0 ml-2 border border-gray-200">
                    {c.hash.substring(0, 7)}
                  </code>
                </div>
                
                <div className="flex items-center gap-4 text-xs text-gray-500 mb-3">
                  <span className="flex items-center gap-1"><User size={10}/> {c.author.split('<')[0].trim()}</span>
                  <span className="flex items-center gap-1"><Clock size={10}/> {new Date(c.time * 1000).toLocaleString()}</span>
                </div>

                <details className="group">
                  <summary className="cursor-pointer text-sm text-blue-600 select-none list-none flex items-center gap-1 hover:text-blue-800 transition-colors">
                    <span className="group-open:hidden">show diff</span>
                    <span className="hidden group-open:inline">hide diff</span>
                  </summary>
                  
                  <div className="mt-3 border rounded overflow-hidden bg-gray-900">
                     <pre className="p-3 text-xs text-gray-100 overflow-x-auto font-mono leading-relaxed max-h-60 overflow-y-auto">
                      <code dangerouslySetInnerHTML={{ 
                        __html: c.diff.split('\n').map(line => {
                          let cls = 'text-gray-400';
                          if (line.startsWith('+')) cls = 'text-green-400 bg-green-900/20';
                          else if (line.startsWith('-')) cls = 'text-red-400 bg-red-900/20';
                          else if (line.startsWith('@@')) cls = 'text-blue-400 bg-blue-900/20 font-bold';
                          
                           // escape html
                          const safe = line.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
                          return `<span class="${cls} block px-2">${safe}</span>`;
                        }).join('')
                      }} />
                    </pre>
                  </div>
                </details>
              </article>
            ))}
          </div>
        </section>

      </main>
    </div>
  );
}